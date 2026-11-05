//! The `upgrade` command: a calendar returned a proof that may reach Bitcoin.
//!
//! The command parses and verifies the proof itself, then compares every
//! Bitcoin attestation it reaches with the supplied block headers. It never
//! trusts a caller's earlier check (ANC-5.1).
use super::anchor::Anchor;
use super::error::AnchorError;
use super::events::AnchorEvent;
use super::state::{AnchorState, BlockHeader};
use kyrbeis_ledger::Hash;
use kyrbeis_ots::proof::Attestation;
use std::collections::BTreeMap;

/// A proof a calendar returned for the anchor's root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeResult {
    /// The root the proof was fetched for; must equal the anchor's root.
    pub root: Hash,
    /// The serialized detached proof.
    pub proof_bytes: Vec<u8>,
}

/// Move a `Pending` anchor to `Confirmed` when a Bitcoin attestation in the
/// proof matches a header. The lowest matching height wins. A rejected call
/// leaves `a` as is.
pub fn upgrade(
    a: &Anchor,
    result: UpgradeResult,
    headers: &BTreeMap<u64, BlockHeader>,
) -> Result<(Anchor, AnchorEvent), AnchorError> {
    if !matches!(a.state, AnchorState::Pending { .. }) {
        return Err(AnchorError::InvalidState);
    }
    if result.root != a.root {
        return Err(AnchorError::RootMismatch);
    }
    let proof =
        kyrbeis_ots::parse::parse(&result.proof_bytes).map_err(|_| AnchorError::BadProof)?;
    let reached =
        kyrbeis_ots::verify::verify(&proof, &a.root).map_err(|_| AnchorError::BadProof)?;

    let mut best: Option<(u64, BlockHeader)> = None;
    for r in &reached {
        let Attestation::Bitcoin { height } = r.attestation else {
            continue;
        };
        let Some(header) = headers.get(&height) else {
            continue;
        };
        if r.message.as_slice() != header.merkle_root.as_slice() {
            continue;
        }
        if best.is_none_or(|(h, _)| height < h) {
            best = Some((height, *header));
        }
    }
    let (bitcoin_height, header) = best.ok_or(AnchorError::HeaderRefused)?;

    let mut next = a.clone();
    next.state = AnchorState::Confirmed {
        bitcoin_height,
        bitcoin_block_hash: header.block_hash,
        proof_bytes: result.proof_bytes,
    };
    next.version += 1;
    let event = AnchorEvent::AnchorConfirmed {
        digest_id: a.digest_id.clone(),
        bitcoin_height,
    };
    Ok((next, event))
}
