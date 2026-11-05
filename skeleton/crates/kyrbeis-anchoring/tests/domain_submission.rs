//! `record_submission` examples (ANC-2.2, 2.5, 2.6, 3.2).
use kyrbeis_anchoring::domain::error::AnchorError;
use kyrbeis_anchoring::domain::events::AnchorEvent;
use kyrbeis_anchoring::domain::request::{RequestInput, request};
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_anchoring::domain::submission::{SubmissionResult, record_submission};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ots::proof::Receipt;

fn requested() -> kyrbeis_anchoring::domain::anchor::Anchor {
    request(
        RequestInput {
            ledger: LedgerId::new("acme".to_string()),
            digest_id: DigestId::new("d-1".to_string()),
            root: [7u8; 32],
        },
        1_000,
    )
    .0
}

fn receipt() -> Receipt {
    Receipt {
        calendar: "https://cal.example".to_string(),
        bytes: vec![1, 2, 3],
    }
}

#[test]
fn submission_moves_to_pending_and_sets_submitted_at() {
    let a = requested();
    let r = vec![receipt()];
    let (b, ev) = record_submission(
        &a,
        SubmissionResult {
            root: [7u8; 32],
            receipts: r.clone(),
        },
        2_000,
    )
    .unwrap();
    assert_eq!(b.state, AnchorState::Pending { receipts: r });
    assert_eq!(b.version, a.version + 1);
    assert_eq!(b.submitted_at, Some(2_000));
    assert_eq!(b.root, a.root);
    assert_eq!(
        ev,
        AnchorEvent::AnchorPending {
            digest_id: a.digest_id.clone()
        }
    );
}

#[test]
fn wrong_root_is_rejected_and_anchor_unchanged() {
    let a = requested();
    let before = a.clone();
    let err = record_submission(
        &a,
        SubmissionResult {
            root: [8u8; 32],
            receipts: vec![receipt()],
        },
        2_000,
    )
    .unwrap_err();
    assert_eq!(err, AnchorError::RootMismatch);
    assert_eq!(a, before);
}

#[test]
fn empty_receipts_are_rejected_with_no_receipts() {
    let a = requested();
    let before = a.clone();
    let err = record_submission(
        &a,
        SubmissionResult {
            root: [7u8; 32],
            receipts: vec![],
        },
        2_000,
    )
    .unwrap_err();
    assert_eq!(err, AnchorError::NoReceipts);
    assert_eq!(a, before);
}

#[test]
fn submission_to_a_non_requested_anchor_is_invalid_state() {
    let a = requested();
    let res = || SubmissionResult {
        root: [7u8; 32],
        receipts: vec![receipt()],
    };
    let (pending, _) = record_submission(&a, res(), 2_000).unwrap();
    let before = pending.clone();
    assert_eq!(
        record_submission(&pending, res(), 3_000).unwrap_err(),
        AnchorError::InvalidState
    );
    assert_eq!(pending, before);

    let mut failed = a.clone();
    failed.state = AnchorState::Failed {
        reason: "x".to_string(),
    };
    assert_eq!(
        record_submission(&failed, res(), 3_000).unwrap_err(),
        AnchorError::InvalidState
    );
}
