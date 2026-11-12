//! Anchor checks: V-ANC.1-4, V-AMS.1-3, V3.1, V3.2, V3.4, V2.2.
use crate::support::anchors::*;
use crate::support::*;
use kyrbeis_anchoring::domain::state::{AnchorState, BlockHeader};
use kyrbeis_anchoring::domain::time::parse_utc;
use kyrbeis_verification::domain::TamperFinding as F;
use kyrbeis_verification::domain::anchors::check_anchors;
use kyrbeis_verification::domain::window::{effective_issued, is_old};
use kyrbeis_verification::domain::{
    HeaderOutcome, IncompleteCheck, IncompleteReason, VerificationInputs, VerifyConfig,
};

const AT_WINDOW: &str = "2026-01-01T06:00:00Z";
const OVER_WINDOW: &str = "2026-01-01T06:00:01Z";

fn run(i: &VerificationInputs) -> (Vec<F>, Vec<IncompleteCheck>) {
    let now = parse_utc(&i.now).unwrap();
    check_anchors(i, &VerifyConfig::default(), now)
}

fn mismatch() -> F {
    F::AnchorMismatch {
        digest_id: id(1),
        bitcoin_height: HEIGHT,
    }
}

#[test]
fn real_proof_against_real_header_passes() {
    // proves V-ANC.1
    let (f, inc) = run(&real_inputs());
    assert!(f.is_empty() && inc.is_empty());
}

#[test]
fn changed_digest_gives_anchor_mismatch() {
    // proves V-ANC.1, V2.2: the proof still stamps the old root.
    let root = [5; 32];
    let a = anchor(1, root, confirmed(HEIGHT, proof_bytes()));
    let i = one_digest(root, Some(a), Some(HeaderOutcome::Found(real_header())));
    assert_eq!(run(&i).0, vec![mismatch()]);
}

#[test]
fn anchor_root_that_differs_from_the_digest_is_a_mismatch() {
    // proves V-ANC.3
    let a = anchor(1, [5; 32], confirmed(HEIGHT, proof_bytes()));
    let i = one_digest(
        proof_root(),
        Some(a),
        Some(HeaderOutcome::Found(real_header())),
    );
    assert_eq!(run(&i).0, vec![mismatch()]);
}

#[test]
fn unparseable_proof_is_a_mismatch() {
    // proves V-ANC.2
    let root = proof_root();
    let a = anchor(1, root, confirmed(HEIGHT, vec![1, 2, 3]));
    let i = one_digest(root, Some(a), Some(HeaderOutcome::Found(real_header())));
    assert_eq!(run(&i).0, vec![mismatch()]);
}

#[test]
fn proof_without_the_claimed_height_is_a_mismatch() {
    // proves V-ANC.1
    let root = proof_root();
    let a = anchor(1, root, confirmed(HEIGHT + 1, proof_bytes()));
    let mut i = one_digest(root, Some(a), None);
    i.headers
        .insert(HEIGHT + 1, HeaderOutcome::Found(real_header()));
    assert_eq!(
        run(&i).0,
        vec![F::AnchorMismatch {
            digest_id: id(1),
            bitcoin_height: HEIGHT + 1
        }]
    );
}

#[test]
fn header_with_another_merkle_root_is_a_mismatch() {
    // proves V-ANC.1
    let other = BlockHeader {
        merkle_root: [8; 32],
        block_hash: [9; 32],
    };
    let mut i = real_inputs();
    i.headers.insert(HEIGHT, HeaderOutcome::Found(other));
    assert_eq!(run(&i).0, vec![mismatch()]);
}

#[test]
fn non_confirmed_anchor_skips_the_proof_check() {
    // proves V-ANC.4: a pending anchor with a bad root is not examined.
    let a = anchor(1, [5; 32], AnchorState::Pending { receipts: vec![] });
    let mut i = one_digest(proof_root(), Some(a), None);
    i.now = "2026-01-01T00:00:01Z".to_string();
    let (f, inc) = run(&i);
    assert!(f.is_empty() && inc.is_empty());
}

#[test]
fn age_at_the_window_adds_nothing() {
    // proves V-AMS.3
    let mut i = one_digest(proof_root(), None, None);
    i.now = AT_WINDOW.to_string();
    assert!(run(&i).0.is_empty());
}

#[test]
fn one_second_over_the_window_is_anchor_missing() {
    // proves V-AMS.1
    let mut i = one_digest(proof_root(), None, None);
    i.now = OVER_WINDOW.to_string();
    assert_eq!(run(&i).0, vec![F::AnchorMissing { digest_id: id(1) }]);
}

#[test]
fn mirror_receipt_with_no_anchor_row_is_anchor_missing() {
    // proves V-AMS.2: young digest, so only the mirror receipt speaks.
    let mut e = entry(1, proof_root());
    e.ots = Some(proof_bytes());
    let mut i = one_digest(proof_root(), None, None);
    i.now = "2026-01-01T00:00:01Z".to_string();
    i.mirror = vec![e];
    assert_eq!(run(&i).0, vec![F::AnchorMissing { digest_id: id(1) }]);
}

#[test]
fn earlier_issued_at_wins() {
    // proves V-AMS.1: the stored time was moved forward; the mirror's is kept.
    let mut i = one_digest(proof_root(), None, None);
    i.digests[0].1.issued_at = "2026-01-01T05:00:00Z".to_string();
    i.mirror = vec![entry(1, proof_root())];
    i.now = OVER_WINDOW.to_string();
    assert_eq!(run(&i).0, vec![F::AnchorMissing { digest_id: id(1) }]);
    let early = effective_issued("2026-01-01T05:00:00Z", Some("2026-01-01T00:00:00Z"));
    assert_eq!(early, Some(parse_utc("2026-01-01T00:00:00Z").unwrap()));
}

#[test]
fn unparseable_issued_at_is_old() {
    // proves V-AMS.1
    assert!(is_old(10, effective_issued("not a time", None), 3600));
    let mut i = one_digest(proof_root(), None, None);
    i.digests[0].1.issued_at = "garbage".to_string();
    i.now = "2026-01-01T00:00:01Z".to_string();
    assert_eq!(run(&i).0, vec![F::AnchorMissing { digest_id: id(1) }]);
}

#[test]
fn each_header_outcome_gives_one_incomplete_check_and_no_finding() {
    // proves V3.1, V3.2, V3.4
    for (outcome, reason) in [
        (HeaderOutcome::NotFound, IncompleteReason::HeaderNotFound),
        (HeaderOutcome::Disagree, IncompleteReason::HeadersDisagree),
        (
            HeaderOutcome::Unavailable,
            IncompleteReason::HeadersUnavailable,
        ),
    ] {
        let mut i = real_inputs();
        i.headers.insert(HEIGHT, outcome);
        let (f, inc) = run(&i);
        assert!(f.is_empty());
        assert_eq!(
            inc,
            vec![IncompleteCheck {
                digest_id: id(1),
                bitcoin_height: HEIGHT,
                reason
            }]
        );
    }
}
