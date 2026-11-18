//! Anchor trigger tests (ANC-13.2, ANC-13.3, ANC-16.5, ANC-16.7).
use crate::common::{fresh_ledger, test_pool};
use kyrbeis_anchoring::domain::receipts::encode_receipts;
use kyrbeis_ots::proof::Receipt;
use sqlx::PgPool;

/// Inserts a ledger, a digest and a pending anchor. Returns the digest id.
async fn seed(pool: &PgPool, doc_n: u64) -> String {
    let ledger = fresh_ledger().as_str().to_string();
    let digest_id = format!("00000000-0000-4000-8000-{doc_n:012}-{ledger}");
    let root = vec![7u8; 32];
    sqlx::query("INSERT INTO ledgers (id) VALUES ($1)")
        .bind(&ledger)
        .execute(pool)
        .await
        .expect("ledger");
    sqlx::query(
        "INSERT INTO digests (id, ledger_id, tip_seq, tree_size, root, issued_at) \
         VALUES ($1, $2, 0, 1, $3, '2026-01-01T00:00:00Z')",
    )
    .bind(&digest_id)
    .bind(&ledger)
    .bind(&root)
    .execute(pool)
    .await
    .expect("digest");
    // Real encoded receipts, so a store reading this shared database can decode the row.
    let receipts = encode_receipts(&[Receipt {
        calendar: "https://cal.example".to_string(),
        bytes: vec![1, 2, 3],
    }])
    .expect("receipts encode");
    sqlx::query(
        "INSERT INTO anchors (digest_id, ledger_id, root, state, receipts, attempts, version, \
         requested_at) VALUES ($1, $2, $3, 'pending', $4, 1, 0, 1767225600)",
    )
    .bind(&digest_id)
    .bind(&ledger)
    .bind(&root)
    .bind(&receipts)
    .execute(pool)
    .await
    .expect("anchor");
    digest_id
}

async fn confirm(pool: &PgPool, id: &str) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query(
        "UPDATE anchors SET state = 'confirmed', bitcoin_height = 100, \
         bitcoin_block_hash = $2, proof = '\\x02'::bytea, version = version + 1, \
         updated_at = now() WHERE digest_id = $1",
    )
    .bind(id)
    .bind(vec![9u8; 32])
    .execute(pool)
    .await
}

// proves ANC-13.1: a pending anchor moves to confirmed.
#[tokio::test]
async fn pending_to_confirmed_works() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let id = seed(&pool, 1).await;
    confirm(&pool, &id).await.expect("pending -> confirmed");
    let (state,): (String,) = sqlx::query_as("SELECT state FROM anchors WHERE digest_id = $1")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .expect("read");
    assert_eq!(state, "confirmed");
}

// proves ANC-13.1: the state column accepts only the four names.
#[tokio::test]
async fn unknown_state_is_rejected() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let id = seed(&pool, 2).await;
    let r = sqlx::query("UPDATE anchors SET state = 'Confirmed' WHERE digest_id = $1")
        .bind(&id)
        .execute(&pool)
        .await;
    assert!(r.is_err());
}

// proves ANC-13.2: a confirmed row cannot be updated.
#[tokio::test]
async fn confirmed_row_cannot_be_updated() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let id = seed(&pool, 3).await;
    confirm(&pool, &id).await.expect("confirm");
    let r = sqlx::query("UPDATE anchors SET attempts = 99 WHERE digest_id = $1")
        .bind(&id)
        .execute(&pool)
        .await;
    assert!(r.is_err(), "update of a confirmed anchor must fail");
    let r = sqlx::query("UPDATE anchors SET state = 'failed' WHERE digest_id = $1")
        .bind(&id)
        .execute(&pool)
        .await;
    assert!(r.is_err(), "leaving confirmed must fail");
}

// proves ANC-13.2: a confirmed row cannot be deleted.
#[tokio::test]
async fn confirmed_row_cannot_be_deleted() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let id = seed(&pool, 4).await;
    confirm(&pool, &id).await.expect("confirm");
    let r = sqlx::query("DELETE FROM anchors WHERE digest_id = $1")
        .bind(&id)
        .execute(&pool)
        .await;
    assert!(r.is_err(), "delete of a confirmed anchor must fail");
}

// proves ANC-13.3: root cannot change on a pending row.
#[tokio::test]
async fn root_cannot_change() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let id = seed(&pool, 5).await;
    let r = sqlx::query("UPDATE anchors SET root = $2 WHERE digest_id = $1")
        .bind(&id)
        .bind(vec![8u8; 32])
        .execute(&pool)
        .await;
    assert!(r.is_err(), "root change must fail");
    let (root,): (Vec<u8>,) = sqlx::query_as("SELECT root FROM anchors WHERE digest_id = $1")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .expect("read");
    assert_eq!(root, vec![7u8; 32]);
}

// proves ANC-13.2: a pending row can still be deleted (only confirmed is protected).
#[tokio::test]
async fn pending_row_can_be_deleted() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let id = seed(&pool, 6).await;
    let done = sqlx::query("DELETE FROM anchors WHERE digest_id = $1")
        .bind(&id)
        .execute(&pool)
        .await
        .expect("delete pending");
    assert_eq!(done.rows_affected(), 1);
}
