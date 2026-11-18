//! Sandbox migration tests (S4.1, S4.2, S4.4, S5.3).

use crate::common::test_pool;
use sqlx::PgPool;

async fn names(pool: &PgPool, sql: &str) -> Vec<String> {
    let rows: Vec<(String,)> = sqlx::query_as(sqlx::AssertSqlSafe(sql.to_string()))
        .fetch_all(pool)
        .await
        .expect("query");
    rows.into_iter().map(|r| r.0).collect()
}

// proves S4.1: migrating three times succeeds.
#[tokio::test]
async fn migrate_three_times_succeeds() {
    let Some(pool) = test_pool().await else {
        return;
    };
    for _ in 0..3 {
        kyrbeis_pg::migrate(&pool).await.expect("migrate");
    }
}

// proves S4.1, S4.2: the sandbox schema has the five journal tables and the
// registry, and neither `outbox` nor `anchors`.
#[tokio::test]
async fn sandbox_tables_present_and_outbox_anchors_absent() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let mut found = names(
        &pool,
        "SELECT table_name::text FROM information_schema.tables \
         WHERE table_schema = 'sandbox'",
    )
    .await;
    found.sort();
    assert_eq!(
        found,
        [
            "blocks",
            "digests",
            "ledgers",
            "revisions",
            "sandboxes",
            "tables"
        ]
    );
}

// proves S4.2: no trigger exists on any sandbox table.
#[tokio::test]
async fn sandbox_tables_have_no_triggers() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let found = names(
        &pool,
        "SELECT t.tgname::text FROM pg_trigger t \
         JOIN pg_class c ON c.oid = t.tgrelid \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = 'sandbox' AND NOT t.tgisinternal",
    )
    .await;
    assert!(found.is_empty(), "sandbox triggers: {found:?}");
}

// proves S4.2: the real tables keep their append-only triggers.
#[tokio::test]
async fn real_triggers_unchanged() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let mut found = names(
        &pool,
        "SELECT t.tgname::text FROM pg_trigger t \
         JOIN pg_class c ON c.oid = t.tgrelid \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = 'public' AND NOT t.tgisinternal",
    )
    .await;
    found.sort();
    let mut expected = vec![
        "anchor_guard",
        "blocks_append_only",
        "blocks_no_truncate",
        "digests_append_only",
        "digests_no_truncate",
        "outbox_guard",
        "outbox_no_truncate",
        "revisions_append_only",
        "revisions_no_truncate",
        "tables_append_only",
        "tables_no_truncate",
    ];
    expected.sort();
    assert_eq!(found, expected);
}

// proves S4.4, S5.3: the tamper role is unprivileged and can only read the
// sandbox tables and update canonical_bytes of sandbox.revisions.
#[tokio::test]
async fn tamper_role_is_least_privilege() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let flags: (bool, bool, bool, bool, bool, bool) = sqlx::query_as(
        "SELECT rolcanlogin, rolsuper, rolcreatedb, rolcreaterole, rolreplication, rolbypassrls \
         FROM pg_roles WHERE rolname = 'sandbox_tamper'",
    )
    .fetch_one(&pool)
    .await
    .expect("role exists");
    assert_eq!(flags, (true, false, false, false, false, false));

    let can = |sql: &'static str| {
        let pool = pool.clone();
        async move {
            let r: (bool,) = sqlx::query_as(sql).fetch_one(&pool).await.expect("priv");
            r.0
        }
    };
    assert!(can("SELECT has_schema_privilege('sandbox_tamper','sandbox','USAGE')").await);
    assert!(!can("SELECT has_schema_privilege('sandbox_tamper','sandbox','CREATE')").await);
    assert!(!can("SELECT has_schema_privilege('sandbox_tamper','public','USAGE')").await);
    assert!(can("SELECT has_table_privilege('sandbox_tamper','sandbox.revisions','SELECT')").await);
    assert!(
        can("SELECT has_column_privilege('sandbox_tamper','sandbox.revisions','canonical_bytes','UPDATE')")
            .await
    );
    assert!(
        !can(
            "SELECT has_column_privilege('sandbox_tamper','sandbox.revisions','leaf_hash','UPDATE')"
        )
        .await
    );
    for p in ["INSERT", "DELETE", "TRUNCATE"] {
        let sql: &'static str = match p {
            "INSERT" => "SELECT has_table_privilege('sandbox_tamper','sandbox.revisions','INSERT')",
            "DELETE" => "SELECT has_table_privilege('sandbox_tamper','sandbox.revisions','DELETE')",
            _ => "SELECT has_table_privilege('sandbox_tamper','sandbox.revisions','TRUNCATE')",
        };
        assert!(!can(sql).await, "tamper role has {p}");
    }
    assert!(!can("SELECT has_table_privilege('sandbox_tamper','sandbox.blocks','UPDATE')").await);
    assert!(!can("SELECT has_table_privilege('sandbox_tamper','public.revisions','SELECT')").await);
    assert!(!can("SELECT has_table_privilege('sandbox_tamper','public.anchors','SELECT')").await);
}
