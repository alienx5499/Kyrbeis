//! Property 12: anchor storage round trip on Postgres (ANC-14.3).
//! Needs `DATABASE_URL`, else skips.
mod common;
use common::{seed_digest, test_pool};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ots::proof::Receipt;
use kyrbeis_pg::PgAnchorStore;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn arb_receipt() -> impl Strategy<Value = Receipt> {
    (
        "https://[a-z]{1,10}\\.example",
        prop::collection::vec(any::<u8>(), 0..64),
    )
        .prop_map(|(calendar, bytes)| Receipt { calendar, bytes })
}

fn arb_state() -> impl Strategy<Value = AnchorState> {
    prop_oneof![
        Just(AnchorState::Requested),
        prop::collection::vec(arb_receipt(), 0..4)
            .prop_map(|receipts| AnchorState::Pending { receipts }),
        (
            0u64..i64::MAX as u64,
            any::<[u8; 32]>(),
            prop::collection::vec(any::<u8>(), 0..128)
        )
            .prop_map(|(h, hash, proof)| AnchorState::Confirmed {
                bitcoin_height: h,
                bitcoin_block_hash: hash,
                proof_bytes: proof,
            }),
        "[a-z ]{0,20}".prop_map(|reason| AnchorState::Failed { reason }),
    ]
}

/// Fields other than ledger and digest id; the state is inserted at version 0.
fn arb_fields()
-> impl Strategy<Value = (AnchorState, [u8; 32], u32, u64, Option<u64>, Option<String>)> {
    (
        arb_state(),
        any::<[u8; 32]>(),
        0u32..1000,
        0u64..i64::MAX as u64,
        prop::option::of(0u64..i64::MAX as u64),
        prop::option::of("[a-z ]{0,20}"),
    )
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_anchor_roundtrip.txt"
        ))),
        ..ProptestConfig::default()
    })]
    // proves ANC-14.3
    // Feature: anchoring, Property 12: Storage round trip
    #[test]
    fn saved_anchor_reads_back_equal(fields in arb_fields()) {
        let (state, root, attempts, requested_at, submitted_at, last_error) = fields;
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(async {
            let Some(pool) = test_pool().await else { return Ok(()) };
            let (ledger, id) = seed_digest(&pool).await;
            let store = PgAnchorStore::new(pool);
            let a = Anchor {
                digest_id: id.clone(),
                ledger,
                root,
                state,
                version: 0,
                attempts,
                requested_at,
                submitted_at,
                last_error,
            };
            store.save(&a, None).await.expect("save");
            prop_assert_eq!(store.get(&id).await.expect("get"), Some(a));
            Ok(())
        })?;
    }
}
