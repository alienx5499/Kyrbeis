//! Property 11: stale versions conflict on Postgres (ANC-14.2).
//! Needs `DATABASE_URL`, else skips.
mod common;
use common::{seed_digest, test_pool};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::JournalError;
use kyrbeis_pg::PgAnchorStore;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_anchor_stale.txt"
        ))),
        ..ProptestConfig::default()
    })]
    // proves ANC-14.2
    // Feature: anchoring, Property 11: Stale versions conflict
    #[test]
    fn stale_expected_version_conflicts(
        steps in 0u64..4,
        wrong in 0u64..12,
        root in any::<[u8; 32]>(),
        attempts in 0u32..1000,
    ) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(async {
            let Some(pool) = test_pool().await else {
                println!("skipped: DATABASE_URL not set");
                return Ok(());
            };
            let (ledger, id) = seed_digest(&pool).await;
            let store = PgAnchorStore::new(pool);
            let mut a = Anchor {
                digest_id: id.clone(),
                ledger,
                root,
                state: AnchorState::Requested,
                version: 0,
                attempts: 0,
                requested_at: 1_700_000_000,
                submitted_at: None,
                last_error: None,
            };
            store.save(&a, None).await.expect("insert");
            for i in 0..steps {
                a.version = i + 1;
                a.attempts = i as u32 + 1;
                store.save(&a, Some(i)).await.expect("advance");
            }
            let stored = store.get(&id).await.expect("get");
            prop_assert_eq!(stored.as_ref(), Some(&a));

            let conflict = |e: &AppError| matches!(e, AppError::Journal(JournalError::VersionConflict));
            let mut candidate = a.clone();
            candidate.attempts = attempts;
            // Any expected version other than the current one.
            let expected = if wrong == steps { wrong + 1 } else { wrong };
            candidate.version = expected + 1;
            let err = store.save(&candidate, Some(expected)).await.expect_err("stale");
            prop_assert!(conflict(&err), "{:?}", err);
            // save(None) on an existing row conflicts.
            candidate.version = 0;
            let err = store.save(&candidate, None).await.expect_err("insert existing");
            prop_assert!(conflict(&err), "{:?}", err);
            prop_assert_eq!(store.get(&id).await.expect("get"), Some(a));
            Ok(())
        })?;
    }
}
