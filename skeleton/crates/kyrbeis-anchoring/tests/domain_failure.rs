//! `record_attempt_failure` and `mark_failed` examples (ANC-2.4, 4.1, 6.1, 6.2).
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::error::AnchorError;
use kyrbeis_anchoring::domain::events::AnchorEvent;
use kyrbeis_anchoring::domain::failure::{mark_failed, record_attempt_failure};
use kyrbeis_anchoring::domain::request::{RequestInput, request};
use kyrbeis_anchoring::domain::state::{AnchorState, RetryBudget};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};

fn requested() -> Anchor {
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

fn confirmed() -> Anchor {
    let mut a = requested();
    a.state = AnchorState::Confirmed {
        bitcoin_height: 5,
        bitcoin_block_hash: [1u8; 32],
        proof_bytes: vec![1, 2],
    };
    a
}

fn failed() -> Anchor {
    let mut a = requested();
    a.state = AnchorState::Failed {
        reason: "x".to_string(),
    };
    a
}

const BUDGET: RetryBudget = RetryBudget {
    max_attempts: 3,
    max_age_secs: 100,
};

#[test]
fn attempt_failure_adds_one_attempt_and_stores_error() {
    let a = requested();
    let b = record_attempt_failure(&a, "calendar down".to_string()).unwrap();
    assert_eq!(b.attempts, a.attempts + 1);
    assert_eq!(b.last_error.as_deref(), Some("calendar down"));
    assert_eq!(b.state, a.state);
    assert_eq!(b.root, a.root);
}

#[test]
fn attempt_failure_bumps_version_so_concurrent_counts_conflict() {
    let a = requested();
    let b = record_attempt_failure(&a, "calendar down".to_string()).unwrap();
    assert_eq!(b.version, a.version + 1);
}

#[test]
fn attempt_failure_replaces_earlier_error() {
    let a = record_attempt_failure(&requested(), "one".to_string()).unwrap();
    let b = record_attempt_failure(&a, "two".to_string()).unwrap();
    assert_eq!(b.attempts, 2);
    assert_eq!(b.last_error.as_deref(), Some("two"));
}

#[test]
fn attempt_failure_rejected_for_confirmed_and_failed() {
    for a in [confirmed(), failed()] {
        let before = a.clone();
        assert_eq!(
            record_attempt_failure(&a, "e".to_string()),
            Err(AnchorError::InvalidState)
        );
        assert_eq!(a, before);
    }
}

fn with_attempts(n: u32) -> Anchor {
    let mut a = requested();
    for _ in 0..n {
        a = record_attempt_failure(&a, "boom".to_string()).unwrap();
    }
    a
}

#[test]
fn mark_failed_at_exact_boundaries_succeeds() {
    let a = with_attempts(3);
    let (b, ev) = mark_failed(&a, BUDGET, 1_100).unwrap();
    assert_eq!(
        b.state,
        AnchorState::Failed {
            reason: "boom".to_string()
        }
    );
    assert_eq!(b.version, a.version + 1);
    assert_eq!(b.attempts, a.attempts);
    assert_eq!(
        ev,
        AnchorEvent::AnchorFailed {
            digest_id: a.digest_id.clone(),
            reason: "boom".to_string()
        }
    );
}

#[test]
fn mark_failed_one_short_on_attempts_is_refused() {
    let a = with_attempts(2);
    let before = a.clone();
    assert_eq!(
        mark_failed(&a, BUDGET, 5_000),
        Err(AnchorError::BudgetNotReached)
    );
    assert_eq!(a, before);
}

#[test]
fn mark_failed_one_second_short_on_age_is_refused() {
    let a = with_attempts(3);
    let before = a.clone();
    assert_eq!(
        mark_failed(&a, BUDGET, 1_099),
        Err(AnchorError::BudgetNotReached)
    );
    assert_eq!(a, before);
}

#[test]
fn mark_failed_with_clock_before_request_is_refused() {
    let a = with_attempts(3);
    assert_eq!(
        mark_failed(&a, BUDGET, 0),
        Err(AnchorError::BudgetNotReached)
    );
}

#[test]
fn mark_failed_rejects_confirmed_and_failed() {
    for a in [confirmed(), failed()] {
        let before = a.clone();
        let mut a2 = a.clone();
        a2.attempts = 99;
        assert_eq!(
            mark_failed(&a2, BUDGET, 9_999),
            Err(AnchorError::InvalidState)
        );
        assert_eq!(a, before);
    }
}
