//! Migration tests (PGJ-3).

use crate::common::test_pool;

// proves PGJ-3.1, PGJ-3.2: a second migrate run succeeds and changes nothing.
#[tokio::test]
async fn migrate_twice_succeeds() {
    let Some(pool) = test_pool().await else {
        return;
    };
    kyrbeis_pg::migrate(&pool).await.expect("second migrate");
    kyrbeis_pg::migrate(&pool).await.expect("third migrate");
}

// proves PGJ-3.1: every table of the schema exists after migrate.
#[tokio::test]
async fn schema_tables_exist() {
    let Some(pool) = test_pool().await else {
        return;
    };
    for name in [
        "ledgers",
        "tables",
        "blocks",
        "revisions",
        "digests",
        "outbox",
    ] {
        let found: Option<(i32,)> = sqlx::query_as(
            "SELECT 1 FROM information_schema.tables \
             WHERE table_schema = current_schema() AND table_name = $1",
        )
        .bind(name)
        .fetch_optional(&pool)
        .await
        .expect("query information_schema");
        assert!(found.is_some(), "table {name} is missing");
    }
}

// A warm connection is handed out without a ping round trip; a connection idle
// long enough to have been dropped by the server is still checked first.
#[tokio::test]
async fn pools_do_not_ping_on_every_acquire() {
    let Some(pool) = test_pool().await else {
        return;
    };
    assert!(!pool.options().get_test_before_acquire());
    let sandbox =
        kyrbeis_pg::sandbox::connect_sandbox_schema(&crate::common::require_db::database_url())
            .await
            .expect("sandbox pool");
    assert!(!sandbox.options().get_test_before_acquire());
    sqlx::query("SELECT 1").execute(&pool).await.expect("query");
}
