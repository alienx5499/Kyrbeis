//! `append_block`: stale positions, atomicity, unknown ledger, concurrency
//! (PGJ-9.1 to PGJ-9.4, PGJ-10.1, PGJ-19.1, PGJ-19.2).
//! Database tests skip when `DATABASE_URL` is unset.
use crate::common::{fresh_ledger, put_new, table, test_pool};
use kyrbeis_ledger::domain::journal::{CommittedBlock, JournalError, JournalEvent, LedgerId};
use kyrbeis_ledger::{AppError, JournalStore};
use kyrbeis_pg::PgJournalStore;
use sqlx::PgPool;

async fn setup(pool: &PgPool) -> (PgJournalStore, LedgerId) {
    let store = PgJournalStore::new(pool.clone());
    let id = fresh_ledger();
    store.create_ledger(&id).await.expect("create ledger");
    let t = table("invoices");
    let event = JournalEvent::TableCreated { table: t.clone() };
    store
        .create_table(&id, &t, &[event])
        .await
        .expect("create table");
    (store, id)
}

/// Builds the next block from the stored tip, without storing it.
async fn next_block(store: &PgJournalStore, id: &LedgerId, docs: &[u64]) -> CommittedBlock {
    let mut tip = store.load_tip(id).await.expect("load tip");
    let writes: Vec<_> = docs.iter().map(|n| put_new("invoices", *n)).collect();
    tip.commit_block(&writes).expect("commit block")
}

async fn count(pool: &PgPool, sql: &str, id: &LedgerId) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_string()))
        .bind(id.as_str())
        .fetch_one(pool)
        .await
        .expect("count")
}

async fn stored_counts(pool: &PgPool, id: &LedgerId) -> (i64, i64, i64) {
    (
        count(pool, "SELECT count(*) FROM blocks WHERE ledger_id = $1", id).await,
        count(
            pool,
            "SELECT count(*) FROM revisions WHERE ledger_id = $1",
            id,
        )
        .await,
        count(
            pool,
            "SELECT count(*) FROM outbox WHERE ledger_id = $1 AND kind <> 'TableCreated'",
            id,
        )
        .await,
    )
}

fn stale() -> AppError {
    AppError::Journal(JournalError::VersionConflict)
}

#[tokio::test]
async fn append_block_stores_block_revisions_and_events() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, id) = setup(&pool).await;
    let block = next_block(&store, &id, &[1, 2]).await;
    store
        .append_block(&id, &block, &block.events)
        .await
        .expect("append");
    // One BlockCommitted plus two RevisionAppended events.
    assert_eq!(stored_counts(&pool, &id).await, (1, 2, 3));
    let tip = store.load_tip(&id).await.expect("tip");
    assert_eq!((tip.next_seq(), tip.next_height()), (2, 1));
}

#[tokio::test]
async fn first_seq_behind_is_refused_and_writes_nothing() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, id) = setup(&pool).await;
    let first = next_block(&store, &id, &[1]).await;
    store
        .append_block(&id, &first, &first.events)
        .await
        .expect("append");
    let before = stored_counts(&pool, &id).await;
    // Same height as the stored tip needs, but first_seq is behind it.
    let mut behind = next_block(&store, &id, &[2]).await;
    behind.first_seq.0 -= 1;
    let err = store
        .append_block(&id, &behind, &behind.events)
        .await
        .expect_err("stale");
    assert_eq!(err, stale());
    assert_eq!(stored_counts(&pool, &id).await, before);
}

#[tokio::test]
async fn height_behind_is_refused_and_writes_nothing() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, id) = setup(&pool).await;
    let first = next_block(&store, &id, &[1]).await;
    store
        .append_block(&id, &first, &first.events)
        .await
        .expect("append");
    let before = stored_counts(&pool, &id).await;
    let mut behind = next_block(&store, &id, &[2]).await;
    behind.height.0 -= 1;
    let err = store
        .append_block(&id, &behind, &behind.events)
        .await
        .expect_err("stale");
    assert_eq!(err, stale());
    assert_eq!(stored_counts(&pool, &id).await, before);
}

#[tokio::test]
async fn replaying_a_stored_block_is_refused() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, id) = setup(&pool).await;
    let block = next_block(&store, &id, &[1]).await;
    store
        .append_block(&id, &block, &block.events)
        .await
        .expect("append");
    let err = store
        .append_block(&id, &block, &block.events)
        .await
        .expect_err("replay");
    assert_eq!(err, stale());
    assert_eq!(stored_counts(&pool, &id).await, (1, 1, 2));
}

#[tokio::test]
async fn failure_mid_block_rolls_back_every_row() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, id) = setup(&pool).await;
    let mut block = next_block(&store, &id, &[1, 2, 3]).await;
    // The third revision repeats a seq, so its insert violates the unique key
    // after the block row, two revisions and no events were written.
    block.revisions[2].seq = block.revisions[1].seq;
    let before = stored_counts(&pool, &id).await;
    let err = store
        .append_block(&id, &block, &block.events)
        .await
        .expect_err("fails");
    assert!(matches!(err, AppError::Store(_)));
    assert_eq!(stored_counts(&pool, &id).await, before);
    // The lock was released: a valid block still goes in.
    let good = next_block(&store, &id, &[4]).await;
    store
        .append_block(&id, &good, &good.events)
        .await
        .expect("append after failure");
}

#[tokio::test]
async fn unknown_ledger_is_reported() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, id) = setup(&pool).await;
    let block = next_block(&store, &id, &[1]).await;
    let missing = fresh_ledger();
    let err = store
        .append_block(&missing, &block, &block.events)
        .await
        .expect_err("unknown");
    assert_eq!(err, AppError::UnknownLedger);
}

/// Commits `blocks` single-write blocks, retrying a stale position a bounded number of times.
async fn writer(store: PgJournalStore, id: LedgerId, base: u64, blocks: u64) {
    for i in 0..blocks {
        let mut done = false;
        for _ in 0..200 {
            let block = next_block(&store, &id, &[base + i]).await;
            match store.append_block(&id, &block, &block.events).await {
                Ok(()) => {
                    done = true;
                    break;
                }
                Err(e) => assert_eq!(e, stale(), "only stale positions may fail"),
            }
        }
        assert!(done, "block {i} not committed within the retry bound");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_writers_give_gapless_seqs_and_heights() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (store, id) = setup(&pool).await;
    let a = tokio::spawn(writer(store.clone(), id.clone(), 1000, 25));
    let b = tokio::spawn(writer(store.clone(), id.clone(), 2000, 25));
    a.await.expect("writer a");
    b.await.expect("writer b");
    let seqs: Vec<i64> =
        sqlx::query_scalar("SELECT seq FROM revisions WHERE ledger_id = $1 ORDER BY seq")
            .bind(id.as_str())
            .fetch_all(&pool)
            .await
            .expect("seqs");
    let heights: Vec<i64> =
        sqlx::query_scalar("SELECT height FROM blocks WHERE ledger_id = $1 ORDER BY height")
            .bind(id.as_str())
            .fetch_all(&pool)
            .await
            .expect("heights");
    let expected: Vec<i64> = (0..50).collect();
    assert_eq!(seqs, expected);
    assert_eq!(heights, expected);
}
