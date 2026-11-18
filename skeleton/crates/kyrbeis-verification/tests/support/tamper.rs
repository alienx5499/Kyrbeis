//! The only place triggers are bypassed: one transaction under an advisory lock.
use sqlx::{PgConnection, PgPool};

/// Fixed key shared by every tamper test process.
pub const TAMPER_LOCK_KEY: i64 = 0x4b59_5242_4549_5301;

/// Every table with a `ledger_id` column, children first.
pub const CHILD_FIRST: [&str; 6] = [
    "anchors",
    "outbox",
    "revisions",
    "blocks",
    "digests",
    "tables",
];

/// Runs `attack` with user triggers off for this transaction only, as a superuser can.
/// `session_replication_role = replica` takes no table lock (ALTER TABLE ... DISABLE TRIGGER
/// would, and deadlocked with tests running in other processes); the advisory lock keeps
/// tamper transactions one at a time.
pub async fn tamper<F>(pool: &PgPool, attack: F)
where
    F: for<'c> AsyncFnOnce(&'c mut PgConnection),
{
    let mut tx = pool.begin().await.expect("begin");
    sqlx::query("SET LOCAL lock_timeout = '10s'")
        .execute(&mut *tx)
        .await
        .expect("timeout");
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(TAMPER_LOCK_KEY)
        .execute(&mut *tx)
        .await
        .expect("advisory lock");
    sqlx::query("SET LOCAL session_replication_role = replica")
        .execute(&mut *tx)
        .await
        .expect("triggers off");
    attack(&mut tx).await;
    tx.commit().await.expect("commit");
}

/// Deletes every row of the ledger, children first, under the same lock.
pub async fn purge(pool: &PgPool, ledger: &kyrbeis_ledger::domain::journal::LedgerId) {
    let id = ledger.as_str().to_string();
    tamper(pool, async |conn| {
        for t in CHILD_FIRST {
            let sql = format!("DELETE FROM {t} WHERE ledger_id = $1");
            sqlx::query(sqlx::AssertSqlSafe(sql.clone()))
                .bind(&id)
                .execute(&mut *conn)
                .await
                .expect("purge");
        }
        sqlx::query("DELETE FROM ledgers WHERE id = $1")
            .bind(&id)
            .execute(&mut *conn)
            .await
            .expect("purge ledger");
    })
    .await;
}
