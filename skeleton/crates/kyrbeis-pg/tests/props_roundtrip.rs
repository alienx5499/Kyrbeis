//! Property 1: revision storage round trip (PGJ-5.3, PGJ-5.4).
//! Needs `DATABASE_URL`, else skips.
//!
//! Blocks built by the ledger domain are appended, then read back with
//! `revisions`. Every stored record must equal the one that was appended, with
//! `canonical_bytes` and `leaf_hash` unchanged.
mod common;

use common::{TABLES, arb_blocks, fresh_ledger, table, test_pool};
use kyrbeis_ledger::JournalStore;
use kyrbeis_ledger::domain::journal::{JournalEvent, RevisionRecord};
use kyrbeis_pg::PgJournalStore;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_roundtrip.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves PGJ-5
    #[test]
    fn appended_revisions_read_back_equal(blocks in arb_blocks(4)) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(async {
            let Some(pool) = test_pool().await else { return Ok(()) };
            let store = PgJournalStore::new(pool);
            let id = fresh_ledger();
            store.create_ledger(&id).await.expect("create ledger");
            for name in TABLES {
                let t = table(name);
                let event = JournalEvent::TableCreated { table: t.clone() };
                store.create_table(&id, &t, &[event]).await.expect("create table");
            }

            let mut appended: Vec<RevisionRecord> = Vec::new();
            for writes in &blocks {
                // Reload the tip each time; blocks the domain refuses are skipped.
                let mut tip = store.load_tip(&id).await.expect("load tip");
                let Ok(block) = tip.commit_block(writes) else { continue };
                store
                    .append_block(&id, &block, &block.events)
                    .await
                    .expect("append block");
                appended.extend(block.revisions.iter().cloned());
            }

            let got = store
                .revisions(&id, 0..appended.len() as u64)
                .await
                .expect("read revisions");
            prop_assert_eq!(got.len(), appended.len());
            for (stored, original) in got.iter().zip(&appended) {
                prop_assert_eq!(&stored.canonical_bytes, &original.canonical_bytes);
                prop_assert_eq!(stored.leaf_hash, original.leaf_hash);
            }
            prop_assert_eq!(got, appended);
            Ok(())
        })?;
    }
}
