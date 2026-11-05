//! Property 4: revision range reads (PGJ-11.3). Needs `DATABASE_URL`, else skips.
//!
//! Revisions are seeded with raw SQL (not `append_block`) and `revisions` is
//! compared with an in-test model: the records with `start <= seq < end`.
mod common;

use common::{TABLES, doc_id, fresh_ledger, table, test_pool};
use kyrbeis_ledger::JournalStore;
use kyrbeis_ledger::domain::journal::{LedgerId, RevisionRecord, RevisionSeq, Version};
use kyrbeis_pg::PgJournalStore;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use sqlx::PgPool;

/// The record stored for position `i`; the model and the seed agree on it.
fn record(i: u64, deleted: bool) -> RevisionRecord {
    RevisionRecord {
        seq: RevisionSeq(i),
        table: table(TABLES[(i % 2) as usize]),
        document_id: doc_id(i),
        version: Version(i),
        canonical_bytes: format!("{{\"i\":{i}}}").into_bytes(),
        leaf_hash: [i as u8 ^ 0x5a; 32],
        deleted,
    }
}

/// Seeds one block holding `records` into a new ledger, inserting in
/// descending seq order so a missing `ORDER BY` shows up as a failure.
async fn seed(pool: &PgPool, id: &LedgerId, records: &[RevisionRecord]) {
    let id = id.as_str();
    sqlx::query("INSERT INTO ledgers (id) VALUES ($1)")
        .bind(id)
        .execute(pool)
        .await
        .expect("ledger");
    for name in TABLES {
        sqlx::query("INSERT INTO tables (ledger_id, name) VALUES ($1, $2)")
            .bind(id)
            .bind(name)
            .execute(pool)
            .await
            .expect("table");
    }
    let Some(last) = records.len().checked_sub(1) else {
        return;
    };
    sqlx::query(
        "INSERT INTO blocks (ledger_id, height, first_seq, last_seq) VALUES ($1, 0, 0, $2)",
    )
    .bind(id)
    .bind(last as i64)
    .execute(pool)
    .await
    .expect("block");
    for r in records.iter().rev() {
        sqlx::query(
            "INSERT INTO revisions (ledger_id, seq, block_height, table_name, document_id, \
             version, deleted, canonical_bytes, leaf_hash) \
             VALUES ($1, $2, 0, $3, $4, $5, $6, $7, $8)",
        )
        .bind(id)
        .bind(r.seq.0 as i64)
        .bind(r.table.as_str())
        .bind(r.document_id.as_str())
        .bind(r.version.0 as i64)
        .bind(r.deleted)
        .bind(&r.canonical_bytes)
        .bind(r.leaf_hash.as_slice())
        .execute(pool)
        .await
        .expect("revision");
    }
}

/// A range bound: mostly near the stored seqs, sometimes at the extremes.
fn bound() -> impl Strategy<Value = u64> {
    prop_oneof![
        8 => 0u64..20,
        1 => Just(i64::MAX as u64),
        1 => Just(u64::MAX),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_range.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves PGJ-12
    #[test]
    fn revisions_returns_exactly_the_seqs_in_range(
        deleted in prop::collection::vec(any::<bool>(), 0..=12),
        start in bound(),
        end in bound(),
    ) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(async {
            let Some(pool) = test_pool().await else { return Ok(()) };
            let stored: Vec<RevisionRecord> = deleted
                .iter()
                .enumerate()
                .map(|(i, d)| record(i as u64, *d))
                .collect();
            let id = fresh_ledger();
            seed(&pool, &id, &stored).await;

            let expected: Vec<RevisionRecord> = stored
                .iter()
                .filter(|r| start <= r.seq.0 && r.seq.0 < end)
                .cloned()
                .collect();
            let got = PgJournalStore::new(pool).revisions(&id, start..end).await;
            prop_assert_eq!(got, Ok(expected));
            Ok(())
        })?;
    }
}
