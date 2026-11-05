//! Property 3: equivalence with the memory adapters (PGJ-18). Needs
//! `DATABASE_URL`, else skips.
//!
//! A generated sequence of valid and invalid blocks goes through
//! `commit_block` on `PgJournalStore` and on `MemoryJournalStore`. Every step
//! result, the stored revisions, `load_tip` and the journal events must match.
mod common;

use common::{TABLES, arb_blocks, fresh_ledger, test_pool};
use kyrbeis_ledger::domain::journal::JournalEvent;
use kyrbeis_ledger::{
    CommitBlock, CreateTable, JournalStore, MemoryJournalStore, commit_block, create_table,
};
use kyrbeis_pg::__test_support::{decode_event, encode_event};
use kyrbeis_pg::PgJournalStore;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use sqlx::Row;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_equivalence.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves PGJ-18
    #[test]
    fn postgres_matches_memory_for_generated_blocks(blocks in arb_blocks(6)) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(async {
            let Some(pool) = test_pool().await else { return Ok(()) };
            let ledger = fresh_ledger();
            let mem = MemoryJournalStore::default();
            let pg = PgJournalStore::new(pool.clone());
            mem.create_ledger(&ledger).await.expect("memory ledger");
            pg.create_ledger(&ledger).await.expect("pg ledger");
            for name in TABLES {
                let cmd = || CreateTable { ledger: ledger.clone(), name: name.to_string() };
                let (m, p) = (create_table(&mem, cmd()).await, create_table(&pg, cmd()).await);
                prop_assert_eq!(format!("{m:?}"), format!("{p:?}"));
            }

            for (i, writes) in blocks.iter().enumerate() {
                let cmd = || CommitBlock { ledger: ledger.clone(), writes: writes.clone() };
                let m = commit_block(&mem, cmd()).await;
                let p = commit_block(&pg, cmd()).await;
                prop_assert_eq!(format!("{m:?}"), format!("{p:?}"), "block {} differs", i);
            }

            prop_assert_eq!(mem.load_tip(&ledger).await, pg.load_tip(&ledger).await);
            prop_assert_eq!(
                mem.revisions(&ledger, 0..u64::MAX).await,
                pg.revisions(&ledger, 0..u64::MAX).await
            );

            let rows = sqlx::query(
                "SELECT kind, payload::text AS payload FROM outbox WHERE ledger_id = $1 ORDER BY id",
            )
            .bind(ledger.as_str())
            .fetch_all(&pool)
            .await
            .expect("read outbox");
            let stored: Vec<(String, JournalEvent)> = rows
                .iter()
                .map(|r| {
                    let (kind, payload): (String, String) = (r.get("kind"), r.get("payload"));
                    let event = decode_event(&kind, &payload).expect("decode stored event");
                    (kind, event)
                })
                .collect();
            let expected: Vec<(String, JournalEvent)> = mem
                .events(&ledger)
                .into_iter()
                .map(|e| (encode_event(&e).0.to_string(), e))
                .collect();
            prop_assert_eq!(stored, expected);
            Ok(())
        })?;
    }
}
