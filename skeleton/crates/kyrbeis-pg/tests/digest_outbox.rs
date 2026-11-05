//! Digest store and outbox cases (PGJ-13, PGJ-20.2). Database tests skip when
//! `DATABASE_URL` is unset.
mod common;
use common::{fresh_ledger, test_pool};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, JournalEvent, LedgerId, RevisionSeq};
use kyrbeis_ledger::{AppError, DigestStore, JournalStore};
use kyrbeis_pg::{PgDigestStore, PgJournalStore};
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

// proves PGJ-13.1
#[tokio::test]
async fn save_then_get_returns_the_digest_and_one_outbox_row() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (ledger, store) = ledger_with_stores(&pool).await;
    let d = digest(3, 7);
    let id = digest_id(&ledger, 1);
    store
        .save(&ledger, &id, &d, &created(&d))
        .await
        .expect("save");
    assert_eq!(store.get(&ledger, &id).await.expect("get"), Some(d));
    assert_eq!(outbox_count(&pool, &ledger).await, 1);
}

// proves PGJ-13.1
#[tokio::test]
async fn list_returns_digests_ascending_by_tree_size() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (ledger, store) = ledger_with_stores(&pool).await;
    for (n, size) in [(1, 5u64), (2, 2), (3, 9)] {
        let d = digest(size, size as u8);
        store
            .save(&ledger, &digest_id(&ledger, n), &d, &created(&d))
            .await
            .expect("save");
    }
    let sizes: Vec<u64> = store
        .list(&ledger)
        .await
        .expect("list")
        .iter()
        .map(|(_, d)| d.tree_size)
        .collect();
    assert_eq!(sizes, vec![2, 5, 9]);
}

// proves PGJ-13.3
#[tokio::test]
async fn get_unknown_is_none_and_list_of_empty_ledger_is_empty() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (ledger, store) = ledger_with_stores(&pool).await;
    assert_eq!(
        store
            .get(&ledger, &digest_id(&ledger, 1))
            .await
            .expect("get"),
        None
    );
    assert!(store.list(&ledger).await.expect("list").is_empty());
}

// proves PGJ-13.2, PGJ-20.2
#[tokio::test]
async fn duplicate_tree_size_fails_and_adds_no_outbox_row() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (ledger, store) = ledger_with_stores(&pool).await;
    let first = digest(4, 1);
    store
        .save(&ledger, &digest_id(&ledger, 1), &first, &created(&first))
        .await
        .expect("first");
    let second = digest(4, 2);
    let err = store
        .save(&ledger, &digest_id(&ledger, 2), &second, &created(&second))
        .await
        .expect_err("duplicate tree_size");
    assert_eq!(err, AppError::Store("digest already stored".into()));
    assert_eq!(outbox_count(&pool, &ledger).await, 1);
    assert_eq!(store.list(&ledger).await.expect("list").len(), 1);
    assert_eq!(
        store
            .get(&ledger, &digest_id(&ledger, 2))
            .await
            .expect("get"),
        None
    );
}
