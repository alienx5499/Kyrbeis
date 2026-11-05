//! Root binding. Covers the commands present in `src/domain` today: `request`
//! and `record_submission`. Later tasks (failure, upgrade) extend the command
//! sequence once those commands exist.
use kyrbeis_anchoring::domain::request::{RequestInput, request};
use kyrbeis_anchoring::domain::submission::{SubmissionResult, record_submission};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ots::proof::Receipt;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_binding.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// One submission attempt: whether it carries the anchor's root, an
/// alternative root, and its receipts (possibly empty).
fn attempt() -> impl Strategy<Value = (bool, [u8; 32], Vec<Vec<u8>>)> {
    (
        any::<bool>(),
        any::<[u8; 32]>(),
        prop::collection::vec(prop::collection::vec(any::<u8>(), 0..20), 0..3),
    )
}

proptest! {
    #![proptest_config(config())]
    // proves ANC-3.1, ANC-3.2
    // Feature: anchoring, Property 4: Root binding
    #[test]
    fn root_never_changes_and_other_roots_are_rejected(
        root in any::<[u8; 32]>(),
        attempts in prop::collection::vec(attempt(), 0..8),
    ) {
        let (mut a, _) = request(
            RequestInput {
                ledger: LedgerId::new("l".to_string()),
                digest_id: DigestId::new("d".to_string()),
                root,
            },
            10,
        );
        prop_assert_eq!(a.root, root);
        for (i, (use_own, other, raw)) in attempts.into_iter().enumerate() {
            let carried = if use_own { root } else { other };
            let receipts: Vec<Receipt> = raw
                .into_iter()
                .map(|bytes| Receipt { calendar: "c".to_string(), bytes })
                .collect();
            let before = a.clone();
            let res = record_submission(
                &a,
                SubmissionResult { root: carried, receipts },
                20 + i as u64,
            );
            if carried != root {
                prop_assert!(res.is_err());
                prop_assert_eq!(&a, &before);
            }
            if let Ok((next, _)) = res {
                prop_assert_eq!(carried, root);
                a = next;
            }
            prop_assert_eq!(a.root, root);
        }
    }
}
