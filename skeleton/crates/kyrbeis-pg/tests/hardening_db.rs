//! Hardening pins for the Postgres adapter (H8.5). These tests need a database:
//! without `DATABASE_URL` they skip, and under `KYRBEIS_REQUIRE_DB=1` (set by
//! `pnpm test:all`) a missing URL fails the run instead.
use crate::common::{fresh_ledger, put_new, table, test_pool};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, JournalEvent, LedgerId, RevisionSeq};
use kyrbeis_ledger::{AppError, DigestStore, JournalStore};
use kyrbeis_pg::{PgDigestStore, PgJournalStore};
use sqlx::PgPool;

/// Structure of both schemas: columns, indexes, triggers, applied migrations.
/// Row data is left out, so parallel tests adding rows do not disturb it.
async fn schema_snapshot(pool: &PgPool) -> Vec<String> {
    let queries = [
        "SELECT table_schema || '.' || table_name || '.' || column_name || ':' || data_type \
         || ':' || is_nullable FROM information_schema.columns \
         WHERE table_schema IN ('public', 'sandbox') ORDER BY 1",
        "SELECT schemaname || '.' || indexname || ' ' || indexdef FROM pg_indexes \
         WHERE schemaname IN ('public', 'sandbox') ORDER BY 1",
        "SELECT c.relname || '.' || t.tgname FROM pg_trigger t \
         JOIN pg_class c ON c.oid = t.tgrelid \
         JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE NOT t.tgisinternal AND n.nspname IN ('public', 'sandbox') ORDER BY 1",
        "SELECT version::text || ':' || encode(checksum, 'hex') || ':' || success::text \
         FROM _sqlx_migrations ORDER BY version",
    ];
    let mut out = Vec::new();
    for q in queries {
        let rows: Vec<String> = sqlx::query_scalar(q)
            .fetch_all(pool)
            .await
            .expect("snapshot query");
        out.push(format!("-- {q}"));
        out.extend(rows);
    }
    out
}

// proves H8.5: migrating again, and re-running the idempotent migration text
// itself, changes no structure and no applied-migration record.
#[tokio::test]
async fn migrate_twice_changes_nothing() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let before = schema_snapshot(&pool).await;
    assert!(
        before.iter().any(|l| l.contains("sandbox.ledgers.id")),
        "snapshot must cover the sandbox schema"
    );
    kyrbeis_pg::migrate(&pool).await.expect("second migrate");
    kyrbeis_pg::migrate(&pool).await.expect("third migrate");
    assert_eq!(schema_snapshot(&pool).await, before);
    // The sandbox migration is written to be re-runnable (`IF NOT EXISTS`):
    // executing its text again must succeed and change nothing.
    sqlx::raw_sql(include_str!("../migrations/0003_sandbox.sql"))
        .execute(&pool)
        .await
        .expect("0003_sandbox.sql must be safe to run twice");
    assert_eq!(schema_snapshot(&pool).await, before);
}

const LEDGER_COUNTS: [&str; 6] = [
    "SELECT count(*) FROM ledgers WHERE id = $1",
    "SELECT count(*) FROM tables WHERE ledger_id = $1",
    "SELECT count(*) FROM blocks WHERE ledger_id = $1",
    "SELECT count(*) FROM revisions WHERE ledger_id = $1",
    "SELECT count(*) FROM digests WHERE ledger_id = $1",
    "SELECT count(*) FROM outbox WHERE ledger_id = $1",
];

async fn row_counts(pool: &PgPool, id: &LedgerId) -> Vec<i64> {
    let mut out = Vec::new();
    for q in LEDGER_COUNTS {
        out.push(
            sqlx::query_scalar(q)
                .bind(id.as_str())
                .fetch_one(pool)
                .await
                .expect("count"),
        );
    }
    out
}

fn digest() -> Digest {
    Digest {
        tip_seq: RevisionSeq(1),
        tree_size: 2,
        root: [9; 32],
        issued_at: "2026-01-01T00:00:02Z".into(),
    }
}

// proves H8.5: the read methods of both stores write no row.
#[tokio::test]
async fn read_methods_write_no_row() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let journal = PgJournalStore::new(pool.clone());
    let digests = PgDigestStore::new(pool.clone());
    let id = fresh_ledger();
    journal.create_ledger(&id).await.expect("create ledger");
    let t = table("invoices");
    let event = JournalEvent::TableCreated { table: t.clone() };
    journal
        .create_table(&id, &t, &[event])
        .await
        .expect("create table");
    let mut tip = journal.load_tip(&id).await.expect("load tip");
    let block = tip
        .commit_block(&[put_new("invoices", 1), put_new("invoices", 2)])
        .expect("commit block");
    journal
        .append_block(&id, &block, &[])
        .await
        .expect("append block");
    let d = digest();
    let digest_id = DigestId::new(format!("{}-d1", id.as_str()));
    let created = vec![JournalEvent::DigestCreated { digest: d.clone() }];
    digests
        .save(&id, &digest_id, &d, &created)
        .await
        .expect("save digest");

    let before = row_counts(&pool, &id).await;
    assert!(
        before.iter().all(|n| *n > 0),
        "every table has a row: {before:?}"
    );

    journal.load_tip(&id).await.expect("load_tip");
    journal.revisions(&id, 0..10).await.expect("revisions");
    journal.revisions(&id, 5..5).await.expect("empty range");
    assert_eq!(
        journal.load_tip(&fresh_ledger()).await.err(),
        Some(AppError::UnknownLedger)
    );
    assert_eq!(digests.list(&id).await.expect("list").len(), 1);
    assert_eq!(digests.get(&id, &digest_id).await.expect("get"), Some(d));
    assert_eq!(
        digests
            .get(&id, &DigestId::new("missing".to_string()))
            .await
            .expect("get missing"),
        None
    );

    assert_eq!(row_counts(&pool, &id).await, before);
}

/// Fragments that would show SQL text or a connection URL in an error.
const FORBIDDEN: [&str; 12] = [
    "SELECT",
    "INSERT",
    "UPDATE",
    "DELETE",
    "FROM",
    "WHERE",
    "VALUES",
    "postgres://",
    "ledger_id",
    "revisions",
    "digests",
    "password",
];

fn assert_clean(what: &str, err: &AppError) {
    let AppError::Store(text) = err else {
        panic!("{what}: expected a store error, got {err:?}");
    };
    assert_eq!(text, "database error", "{what}");
    let shown = format!("{err} {err:?}");
    for bad in FORBIDDEN {
        assert!(
            !shown.contains(bad),
            "{what}: error text contains {bad:?}: {shown}"
        );
    }
}

// proves H8.5: store errors, from a real constraint failure and from a closed
// pool, carry no SQL text and no connection URL.
#[tokio::test]
async fn journal_and_digest_store_errors_have_no_sql_or_url() {
    let Some(pool) = test_pool().await else {
        return;
    };
    // A real database error: a digest for a ledger that does not exist.
    let id = fresh_ledger();
    let d = digest();
    let created = vec![JournalEvent::DigestCreated { digest: d.clone() }];
    let err = PgDigestStore::new(pool.clone())
        .save(&id, &DigestId::new("fk".to_string()), &d, &created)
        .await
        .expect_err("foreign key violation");
    assert_clean("digest save, foreign key", &err);

    // Every method over a closed pool.
    let closed = test_pool().await.expect("pool");
    closed.close().await;
    let journal = PgJournalStore::new(closed.clone());
    let digests = PgDigestStore::new(closed);
    let t = table("invoices");
    let event = JournalEvent::TableCreated { table: t.clone() };
    let block = {
        let mut tip = kyrbeis_ledger::domain::journal::LedgerTip::new(id.clone());
        tip.create_table(t.clone()).expect("table");
        tip.commit_block(&[put_new("invoices", 1)]).expect("block")
    };
    let dig = DigestId::new("x".to_string());
    assert_clean(
        "create_ledger",
        &journal.create_ledger(&id).await.unwrap_err(),
    );
    assert_clean("load_tip", &journal.load_tip(&id).await.unwrap_err());
    assert_clean(
        "create_table",
        &journal.create_table(&id, &t, &[event]).await.unwrap_err(),
    );
    assert_clean(
        "append_block",
        &journal.append_block(&id, &block, &[]).await.unwrap_err(),
    );
    assert_clean(
        "revisions",
        &journal.revisions(&id, 0..3).await.unwrap_err(),
    );
    assert_clean(
        "digest save",
        &digests.save(&id, &dig, &d, &created).await.unwrap_err(),
    );
    assert_clean("digest list", &digests.list(&id).await.unwrap_err());
    assert_clean("digest get", &digests.get(&id, &dig).await.unwrap_err());
}
