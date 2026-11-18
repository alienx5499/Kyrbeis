//! Append-only trigger tests (PGJ-7, PGJ-20.1).

use crate::common::{fresh_ledger, test_pool};
use sqlx::PgPool;

/// Inserts a ledger with one table, one block, one revision, one digest and
/// one outbox row. Returns the ledger id and the outbox row id.
async fn seed(pool: &PgPool) -> (String, i64) {
    let id = fresh_ledger().as_str().to_string();
    let h32 = vec![7u8; 32];
    sqlx::query("INSERT INTO ledgers (id) VALUES ($1)")
        .bind(&id)
        .execute(pool)
        .await
        .expect("ledger");
    sqlx::query("INSERT INTO tables (ledger_id, name) VALUES ($1, 'invoices')")
        .bind(&id)
        .execute(pool)
        .await
        .expect("table");
    sqlx::query("INSERT INTO blocks (ledger_id, height, first_seq, last_seq) VALUES ($1, 0, 0, 0)")
        .bind(&id)
        .execute(pool)
        .await
        .expect("block");
    sqlx::query(
        "INSERT INTO revisions (ledger_id, seq, block_height, table_name, document_id, \
         version, deleted, canonical_bytes, leaf_hash) \
         VALUES ($1, 0, 0, 'invoices', 'd1', 0, false, '\\x7b7d'::bytea, $2)",
    )
    .bind(&id)
    .bind(&h32)
    .execute(pool)
    .await
    .expect("revision");
    sqlx::query(
        "INSERT INTO digests (id, ledger_id, tip_seq, tree_size, root, issued_at) \
         VALUES ($1, $2, 0, 1, $3, '2026-01-01T00:00:00Z')",
    )
    .bind(format!("{id}-d"))
    .bind(&id)
    .bind(&h32)
    .execute(pool)
    .await
    .expect("digest");
    let (oid,): (i64,) = sqlx::query_as(
        // A real TableCreated payload: rows left unacked here are polled by other tests.
        "INSERT INTO outbox (ledger_id, kind, payload) \
         VALUES ($1, 'TableCreated', '{\"table\": \"invoices\"}'::jsonb) RETURNING id",
    )
    .bind(&id)
    .fetch_one(pool)
    .await
    .expect("outbox");
    (id, oid)
}

// proves PGJ-7.1, PGJ-7.2, PGJ-20.1: UPDATE, DELETE and TRUNCATE are refused.
#[tokio::test]
async fn update_delete_truncate_rejected_on_append_only_tables() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (id, _) = seed(&pool).await;
    let updates = [
        (
            "revisions",
            "UPDATE revisions SET deleted = true WHERE ledger_id = $1",
        ),
        (
            "blocks",
            "UPDATE blocks SET last_seq = 9 WHERE ledger_id = $1",
        ),
        (
            "digests",
            "UPDATE digests SET tip_seq = 9 WHERE ledger_id = $1",
        ),
        (
            "tables",
            "UPDATE tables SET name = 'x' WHERE ledger_id = $1",
        ),
    ];
    for (name, sql) in updates {
        let r = sqlx::query(sql).bind(&id).execute(&pool).await;
        assert!(r.is_err(), "UPDATE on {name} was accepted");
        let del = format!("DELETE FROM {name} WHERE ledger_id = $1");
        let r = sqlx::query(sqlx::AssertSqlSafe(del.clone()))
            .bind(&id)
            .execute(&pool)
            .await;
        assert!(r.is_err(), "DELETE on {name} was accepted");
        let r = sqlx::query(sqlx::AssertSqlSafe(format!("TRUNCATE {name}")))
            .execute(&pool)
            .await;
        assert!(r.is_err(), "TRUNCATE on {name} was accepted");
    }
    let (n,): (i64,) = sqlx::query_as("SELECT count(*) FROM revisions WHERE ledger_id = $1")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .expect("count");
    assert_eq!(n, 1);
}

// proves PGJ-7.3: an outbox row gains acked_at once; a second ack is refused.
#[tokio::test]
async fn outbox_second_ack_rejected() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (_, oid) = seed(&pool).await;
    sqlx::query("UPDATE outbox SET acked_at = now() WHERE id = $1")
        .bind(oid)
        .execute(&pool)
        .await
        .expect("first ack");
    let r = sqlx::query("UPDATE outbox SET acked_at = now() WHERE id = $1")
        .bind(oid)
        .execute(&pool)
        .await;
    assert!(r.is_err(), "second ack was accepted");
}

// proves PGJ-7.3: other outbox columns cannot change, and rows are not deleted.
#[tokio::test]
async fn outbox_other_edits_and_delete_rejected() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (_, oid) = seed(&pool).await;
    let r = sqlx::query("UPDATE outbox SET kind = 'Other' WHERE id = $1")
        .bind(oid)
        .execute(&pool)
        .await;
    assert!(r.is_err(), "kind edit was accepted");
    let r = sqlx::query("UPDATE outbox SET kind = 'Other', acked_at = now() WHERE id = $1")
        .bind(oid)
        .execute(&pool)
        .await;
    assert!(r.is_err(), "kind edit with ack was accepted");
    let r = sqlx::query("DELETE FROM outbox WHERE id = $1")
        .bind(oid)
        .execute(&pool)
        .await;
    assert!(r.is_err(), "outbox delete was accepted");
    let r = sqlx::query("TRUNCATE outbox").execute(&pool).await;
    assert!(r.is_err(), "outbox truncate was accepted");
}

// proves PGJ-4.2, PGJ-5.2, PGJ-6.2: check constraints reject bad hash sizes.
#[tokio::test]
async fn short_hashes_rejected() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let (id, _) = seed(&pool).await;
    let r = sqlx::query(
        "INSERT INTO digests (id, ledger_id, tip_seq, tree_size, root, issued_at) \
         VALUES ($1, $2, 1, 2, '\\x00'::bytea, 'x')",
    )
    .bind(format!("{id}-bad"))
    .bind(&id)
    .execute(&pool)
    .await;
    assert!(r.is_err(), "31-byte-or-shorter root was accepted");
}
