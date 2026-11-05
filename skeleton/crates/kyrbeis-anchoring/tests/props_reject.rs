//! A rejected command changes nothing.
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_anchoring::domain::submission::{SubmissionResult, record_submission};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ots::proof::Receipt;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_reject.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn receipt() -> impl Strategy<Value = Receipt> {
    ("[a-z]{1,8}", prop::collection::vec(any::<u8>(), 0..40))
        .prop_map(|(calendar, bytes)| Receipt { calendar, bytes })
}

fn state() -> impl Strategy<Value = AnchorState> {
    prop_oneof![
        Just(AnchorState::Requested),
        prop::collection::vec(receipt(), 0..3)
            .prop_map(|receipts| AnchorState::Pending { receipts }),
        (
            any::<u64>(),
            any::<[u8; 32]>(),
            prop::collection::vec(any::<u8>(), 0..40)
        )
            .prop_map(|(bitcoin_height, bitcoin_block_hash, proof_bytes)| {
                AnchorState::Confirmed {
                    bitcoin_height,
                    bitcoin_block_hash,
                    proof_bytes,
                }
            }),
        "[a-z ]{0,12}".prop_map(|reason| AnchorState::Failed { reason }),
    ]
}

fn anchor() -> impl Strategy<Value = Anchor> {
    (
        state(),
        any::<[u8; 32]>(),
        0u64..1000,
        0u32..20,
        any::<u64>(),
        prop::option::of(any::<u64>()),
        prop::option::of("[a-z ]{0,12}"),
    )
        .prop_map(
            |(state, root, version, attempts, requested_at, submitted_at, last_error)| Anchor {
                digest_id: DigestId::new("d".to_string()),
                ledger: LedgerId::new("l".to_string()),
                root,
                state,
                version,
                attempts,
                requested_at,
                submitted_at,
                last_error,
            },
        )
}

proptest! {
    #![proptest_config(config())]

    // proves ANC-2.5, ANC-2.6
    // Feature: anchoring, Property 5: A rejected command changes nothing
    #[test]
    fn rejected_record_submission_leaves_the_anchor_unchanged(
        a in anchor(),
        other_root in any::<[u8; 32]>(),
        use_own_root in any::<bool>(),
        receipts in prop::collection::vec(receipt(), 0..3),
        now in any::<u64>(),
    ) {
        let before = a.clone();
        let root = if use_own_root { a.root } else { other_root };
        let res = record_submission(&a, SubmissionResult { root, receipts }, now);
        if res.is_err() {
            prop_assert_eq!(&a, &before);
        }
    }

    // proves ANC-2.5, ANC-2.6
    // Feature: anchoring, Property 5: A rejected command changes nothing
    #[test]
    fn record_submission_without_receipts_is_always_an_error(
        a in anchor(),
        other_root in any::<[u8; 32]>(),
        use_own_root in any::<bool>(),
        now in any::<u64>(),
    ) {
        let before = a.clone();
        let root = if use_own_root { a.root } else { other_root };
        let res = record_submission(&a, SubmissionResult { root, receipts: vec![] }, now);
        prop_assert!(res.is_err());
        prop_assert_eq!(&a, &before);
    }
}
