//! Outbox cases (PGJ-15, PGJ-20.3), split from digest_outbox.rs. Database tests skip when
//! `DATABASE_URL` is unset.
#![allow(dead_code, unused_imports)]
mod common;
use common::{fresh_ledger, put_new, test_pool};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, JournalEvent, LedgerId, RevisionSeq};
use kyrbeis_ledger::{
    AppError, CommitBlock, CreateTable, DigestStore, JournalStore, commit_block, create_table,
};
use kyrbeis_pg::{OutboxEvent, PgDigestStore, PgJournalStore, PgOutbox};
use sqlx::PgPool;

fn digest(tree_size: u64, fill: u8) -> Digest {
    Digest {
        tip_seq: RevisionSeq(tree_size - 1),
        tree_size,
        root: [fill; 32],
        issued_at: format!("2026-01-01T00:00:{tree_size:02}Z"),
    }
}

fn digest_id(ledger: &LedgerId, n: u64) -> DigestId {
    DigestId::new(format!("{}-d{n}", ledger.as_str()))
}

fn created(d: &Digest) -> Vec<JournalEvent> {
    vec![JournalEvent::DigestCreated { digest: d.clone() }]
}

async fn outbox_count(pool: &PgPool, ledger: &LedgerId) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM outbox WHERE ledger_id = $1 AND kind = 'DigestCreated'",
    )
    .bind(ledger.as_str())
    .fetch_one(pool)
    .await
    .expect("count outbox rows")
}

async fn ledger_with_stores(pool: &PgPool) -> (LedgerId, PgDigestStore) {
    let id = fresh_ledger();
    PgJournalStore::new(pool.clone())
        .create_ledger(&id)
        .await
        .expect("create ledger");
    (id, PgDigestStore::new(pool.clone()))
}

// ---- outbox (PGJ-15, PGJ-20.3) ---------------------------------------------
// The outbox is shared by every test, so these cases find their own events by id.

const BIG: u32 = 1_000_000;

async fn own_ids(pool: &PgPool, ledger: &LedgerId) -> Vec<i64> {
    sqlx::query_scalar(
        "SELECT id FROM outbox WHERE ledger_id = $1 AND kind = 'DigestCreated' ORDER BY id",
    )
    .bind(ledger.as_str())
    .fetch_all(pool)
    .await
    .expect("own outbox ids")
}

async fn poll_own(outbox: &PgOutbox, ids: &[i64]) -> Vec<OutboxEvent> {
    let all = outbox.poll("DigestCreated", BIG).await.expect("poll");
    all.into_iter().filter(|e| ids.contains(&e.id)).collect()
}

async fn acked_at(pool: &PgPool, id: i64) -> Option<String> {
    sqlx::query_scalar("SELECT acked_at::text FROM outbox WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .expect("read acked_at")
}

/// Saves `n` digests with tree sizes 1..=n and returns the ledger and its outbox ids.
async fn ledger_with_digests(pool: &PgPool, n: u64) -> (LedgerId, Vec<Digest>, Vec<i64>) {
    let (ledger, store) = ledger_with_stores(pool).await;
    let mut digests = Vec::new();
    for size in 1..=n {
        let d = digest(size, size as u8);
        store
            .save(&ledger, &digest_id(&ledger, size), &d, &created(&d))
            .await
            .expect("save");
        digests.push(d);
    }
    let ids = own_ids(pool, &ledger).await;
    (ledger, digests, ids)
}

// proves PGJ-15.1, PGJ-20.3
#[tokio::test]
async fn poll_returns_digest_created_after_issue_digest() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let journal = PgJournalStore::new(pool.clone());
    let ledger = fresh_ledger();
    journal.create_ledger(&ledger).await.expect("create ledger");
    create_table(
        &journal,
        CreateTable {
            ledger: ledger.clone(),
            name: "invoices".into(),
        },
    )
    .await
    .expect("create table");
    commit_block(
        &journal,
        CommitBlock {
            ledger: ledger.clone(),
            writes: vec![put_new("invoices", 1)],
        },
    )
    .await
    .expect("commit");
    let tip = journal.load_tip(&ledger).await.expect("tip");
    let d = tip
        .issue_digest("2026-01-01T00:00:00Z")
        .expect("issue digest");
    let store = PgDigestStore::new(pool.clone());
    store
        .save(&ledger, &digest_id(&ledger, 1), &d, &created(&d))
        .await
        .expect("save");
    let ids = own_ids(&pool, &ledger).await;
    let events = poll_own(&PgOutbox::new(pool), &ids).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event, JournalEvent::DigestCreated { digest: d });
}

// proves PGJ-15.2
#[tokio::test]
async fn poll_with_limit_zero_returns_nothing() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let _ = ledger_with_digests(&pool, 1).await;
    assert!(
        PgOutbox::new(pool)
            .poll("DigestCreated", 0)
            .await
            .expect("poll")
            .is_empty()
    );
}

// proves PGJ-15.1
#[tokio::test]
async fn poll_returns_at_most_limit_by_ascending_id() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let _ = ledger_with_digests(&pool, 3).await;
    let events = PgOutbox::new(pool)
        .poll("DigestCreated", 2)
        .await
        .expect("poll");
    assert_eq!(events.len(), 2);
    assert!(events[0].id < events[1].id);
}

// proves PGJ-15.1
#[tokio::test]
async fn poll_returns_own_events_in_stored_order() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (_, digests, ids) = ledger_with_digests(&pool, 3).await;
    let events = poll_own(&PgOutbox::new(pool), &ids).await;
    let got: Vec<JournalEvent> = events.into_iter().map(|e| e.event).collect();
    let want: Vec<JournalEvent> = digests
        .into_iter()
        .map(|digest| JournalEvent::DigestCreated { digest })
        .collect();
    assert_eq!(got, want);
}

// proves PGJ-15.3
#[tokio::test]
async fn ack_hides_the_event_from_poll() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (_, _, ids) = ledger_with_digests(&pool, 2).await;
    let outbox = PgOutbox::new(pool.clone());
    outbox.ack(ids[0]).await.expect("ack");
    let left: Vec<i64> = poll_own(&outbox, &ids).await.iter().map(|e| e.id).collect();
    assert_eq!(left, vec![ids[1]]);
    assert!(acked_at(&pool, ids[0]).await.is_some());
}

// proves PGJ-15.4
#[tokio::test]
async fn second_ack_succeeds_and_leaves_acked_at_unchanged() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (_, _, ids) = ledger_with_digests(&pool, 1).await;
    let outbox = PgOutbox::new(pool.clone());
    outbox.ack(ids[0]).await.expect("first ack");
    let first = acked_at(&pool, ids[0]).await;
    outbox.ack(ids[0]).await.expect("second ack");
    assert_eq!(acked_at(&pool, ids[0]).await, first);
}
