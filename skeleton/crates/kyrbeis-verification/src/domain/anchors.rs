//! Anchor checks: confirmed proofs against digests and Bitcoin headers, and
//! anchors that are missing once the Window has passed.
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::{Digest, DigestId};
use kyrbeis_ots::proof::Attestation;

use super::config::VerifyConfig;
use super::finding::{IncompleteCheck, IncompleteReason, TamperFinding};
use super::inputs::{HeaderOutcome, VerificationInputs};
use super::window::{effective_issued, is_old};

/// Findings and unfinished checks for every stored digest and mirror entry.
/// `now_secs` is the run's clock; the caller has already rejected a bad one.
pub fn check_anchors(
    inputs: &VerificationInputs,
    cfg: &VerifyConfig,
    now_secs: u64,
) -> (Vec<TamperFinding>, Vec<IncompleteCheck>) {
    let mut findings = Vec::new();
    let mut incomplete = Vec::new();
    for (id, digest) in &inputs.digests {
        let anchor = inputs.anchors.get(id).and_then(Option::as_ref);
        if let Some(a) = anchor
            && let AnchorState::Confirmed { .. } = a.state
        {
            match check_confirmed(inputs, id, digest, a) {
                Step::Pass => {}
                Step::Mismatch(f) => findings.push(f),
                Step::Incomplete(c) => incomplete.push(c),
            }
            continue;
        }
        let mirror = inputs
            .mirror
            .iter()
            .find(|m| m.tree_size == digest.tree_size)
            .map(|m| m.issued_at.as_str());
        let issued = effective_issued(&digest.issued_at, mirror);
        if is_old(now_secs, issued, cfg.window_secs) {
            findings.push(TamperFinding::AnchorMissing {
                digest_id: id.clone(),
            });
        }
    }
    for m in &inputs.mirror {
        if m.ots.is_some() && inputs.anchors.get(&m.digest_id).is_none_or(Option::is_none) {
            findings.push(TamperFinding::AnchorMissing {
                digest_id: m.digest_id.clone(),
            });
        }
    }
    (findings, incomplete)
}

enum Step {
    Pass,
    Mismatch(TamperFinding),
    Incomplete(IncompleteCheck),
}

fn check_confirmed(
    inputs: &VerificationInputs,
    id: &DigestId,
    digest: &Digest,
    anchor: &Anchor,
) -> Step {
    let AnchorState::Confirmed {
        bitcoin_height,
        proof_bytes,
        ..
    } = &anchor.state
    else {
        return Step::Pass;
    };
    let height = *bitcoin_height;
    let bad = || {
        Step::Mismatch(TamperFinding::AnchorMismatch {
            digest_id: id.clone(),
            bitcoin_height: height,
        })
    };
    if anchor.root != digest.root {
        return bad();
    }
    let Ok(proof) = kyrbeis_ots::parse::parse(proof_bytes) else {
        return bad();
    };
    // The proof runs from the stored digest root, never from `anchor.root`.
    let Ok(reached) = kyrbeis_ots::verify::verify(&proof, &digest.root) else {
        return bad();
    };
    let messages: Vec<&[u8]> = reached
        .iter()
        .filter(|r| matches!(r.attestation, Attestation::Bitcoin { height: h } if h == height))
        .map(|r| r.message.as_slice())
        .collect();
    if messages.is_empty() {
        return bad();
    }
    let incomplete = |reason| {
        Step::Incomplete(IncompleteCheck {
            digest_id: id.clone(),
            bitcoin_height: height,
            reason,
        })
    };
    match inputs.headers.get(&height) {
        Some(HeaderOutcome::Found(h)) if messages.contains(&h.merkle_root.as_slice()) => Step::Pass,
        Some(HeaderOutcome::Found(_)) => bad(),
        Some(HeaderOutcome::NotFound) => incomplete(IncompleteReason::HeaderNotFound),
        Some(HeaderOutcome::Disagree) => incomplete(IncompleteReason::HeadersDisagree),
        Some(HeaderOutcome::Unavailable) | None => incomplete(IncompleteReason::HeadersUnavailable),
    }
}
