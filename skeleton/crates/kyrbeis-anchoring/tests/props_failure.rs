//! Failure needs the whole retry budget.
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::error::AnchorError;
use kyrbeis_anchoring::domain::events::AnchorEvent;
use kyrbeis_anchoring::domain::failure::mark_failed;
use kyrbeis_anchoring::domain::state::{AnchorState, RetryBudget};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ots::proof::Receipt;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_failure.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn non_terminal() -> impl Strategy<Value = AnchorState> {
    prop_oneof![
        Just(AnchorState::Requested),
        prop::collection::vec(
            ("[a-z]{1,8}", prop::collection::vec(any::<u8>(), 0..20))
                .prop_map(|(calendar, bytes)| Receipt { calendar, bytes }),
            1..3
        )
        .prop_map(|receipts| AnchorState::Pending { receipts }),
    ]
}

fn anchor() -> impl Strategy<Value = Anchor> {
    (
        non_terminal(),
        any::<[u8; 32]>(),
        0u64..1000,
        0u32..12,
        0u64..1_000_000,
        prop::option::of("[a-z ]{0,12}"),
    )
        .prop_map(
            |(state, root, version, attempts, requested_at, last_error)| Anchor {
                digest_id: DigestId::new("d".to_string()),
                ledger: LedgerId::new("l".to_string()),
                root,
                state,
                version,
                attempts,
                requested_at,
                submitted_at: None,
                last_error,
            },
        )
}

proptest! {
    #![proptest_config(config())]

    // proves ANC-6.2
    // Feature: anchoring, Property 8: Failure needs the whole budget
    #[test]
    fn mark_failed_succeeds_iff_attempts_and_age_reached(
        a in anchor(),
        max_attempts in 0u32..12,
        max_age_secs in 0u64..1_000_000,
        now in 0u64..2_000_000,
    ) {
        let budget = RetryBudget { max_attempts, max_age_secs };
        let before = a.clone();
        let reached = a.attempts >= max_attempts
            && now.saturating_sub(a.requested_at) >= max_age_secs
            && now >= a.requested_at;
        match mark_failed(&a, budget, now) {
            Ok((b, ev)) => {
                prop_assert!(reached);
                let reason = a.last_error.clone().unwrap_or_default();
                prop_assert_eq!(b.state, AnchorState::Failed { reason: reason.clone() });
                prop_assert_eq!(b.version, a.version + 1);
                prop_assert_eq!(
                    ev,
                    AnchorEvent::AnchorFailed { digest_id: a.digest_id.clone(), reason }
                );
            }
            Err(e) => {
                prop_assert!(!reached);
                prop_assert_eq!(e, AnchorError::BudgetNotReached);
            }
        }
        prop_assert_eq!(&a, &before);
    }
}
