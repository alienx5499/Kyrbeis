//! `document_revisions` equals a full scan filtered by document (S4.1, S4.2, S4.3),
//! and `latest_revision` is its last row.
//! Needs `DATABASE_URL`, else skips.

use crate::common::{TABLES, arb_blocks, doc_id, fresh_ledger, table, test_pool};
use kyrbeis_ledger::JournalStore;
use kyrbeis_ledger::domain::journal::JournalEvent;
use kyrbeis_pg::PgJournalStore;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_document_revisions.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves S4
    #[test]
    fn document_revisions_matches_full_scan(blocks in arb_blocks(4)) {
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
            for writes in &blocks {
                let mut tip = store.load_tip(&id).await.expect("load tip");
                let Ok(block) = tip.commit_block(writes) else { continue };
                store
                    .append_block(&id, &block, &block.events)
                    .await
                    .expect("append block");
            }

            let all = store.revisions(&id, 0..u64::MAX).await.expect("full scan");
            for name in TABLES {
                let t = table(name);
                // Documents 0..4 are the generators' pool; 4 is never written.
                for n in 0..5 {
                    let d = doc_id(n);
                    let scan: Vec<_> = all
                        .iter()
                        .filter(|r| r.table == t && r.document_id == d)
                        .cloned()
                        .collect();
                    let direct = store
                        .document_revisions(&id, &t, &d)
                        .await
                        .expect("document revisions");
                    let latest = store
                        .latest_revision(&id, &t, &d)
                        .await
                        .expect("latest revision");
                    prop_assert_eq!(latest.as_ref(), scan.last());
                    prop_assert_eq!(direct, scan);
                }
            }
            Ok(())
        })?;
    }
}
