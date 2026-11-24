//! Ledger, table and read methods of `PgJournalStore` (PGJ-11, PGJ-12, PGJ-14.3).
//! Database tests skip when `DATABASE_URL` is unset.

use crate::common::{doc_id, fresh_ledger, put_new, table, test_pool};
use kyrbeis_ledger::domain::journal::{JournalEvent, LedgerId, Version, WriteOp};
use kyrbeis_ledger::{AppError, JournalStore};
use kyrbeis_pg::PgJournalStore;
use sqlx::PgPool;

async fn outbox_count(pool: &PgPool, ledger: &LedgerId, kind: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM outbox WHERE ledger_id = $1 AND kind = $2")
        .bind(ledger.as_str())
        .bind(kind)
        .fetch_one(pool)
        .await
        .expect("count outbox rows")
}

fn created(name: &str) -> Vec<JournalEvent> {
    vec![JournalEvent::TableCreated { table: table(name) }]
}

#[tokio::test]
async fn create_ledger_twice_fails_with_memory_message() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let store = PgJournalStore::new(pool);
    let id = fresh_ledger();
    store.create_ledger(&id).await.expect("first create");
    let err = store.create_ledger(&id).await.expect_err("second create");
    assert_eq!(err, AppError::Store("ledger already exists".into()));
}

#[tokio::test]
async fn create_table_twice_keeps_one_outbox_row() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let store = PgJournalStore::new(pool.clone());
    let id = fresh_ledger();
    store.create_ledger(&id).await.expect("create ledger");
    let t = table("invoices");
    store
        .create_table(&id, &t, &created("invoices"))
        .await
        .expect("first table");
    let err = store
        .create_table(&id, &t, &created("invoices"))
        .await
        .expect_err("second table");
    assert_eq!(err, AppError::Store("table already stored".into()));
    assert_eq!(outbox_count(&pool, &id, "TableCreated").await, 1);
}

#[tokio::test]
async fn unknown_ledger_is_reported_by_every_method() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let store = PgJournalStore::new(pool.clone());
    let id = fresh_ledger();
    assert_eq!(
        store.load_tip(&id).await.err(),
        Some(AppError::UnknownLedger)
    );
    assert_eq!(
        store.revisions(&id, 0..10).await.err(),
        Some(AppError::UnknownLedger)
    );
    let t = table("invoices");
    assert_eq!(
        store.latest_revision(&id, &t, &doc_id(1)).await.err(),
        Some(AppError::UnknownLedger)
    );
    let err = store
        .create_table(&id, &t, &created("invoices"))
        .await
        .expect_err("no ledger");
    assert_eq!(err, AppError::UnknownLedger);
    assert_eq!(outbox_count(&pool, &id, "TableCreated").await, 0);
}

#[tokio::test]
async fn load_tip_after_restart_restores_tables() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let store = PgJournalStore::new(pool);
    let id = fresh_ledger();
    store.create_ledger(&id).await.expect("create ledger");
    for name in ["invoices", "notes"] {
        store
            .create_table(&id, &table(name), &created(name))
            .await
            .expect("table");
    }
    // A second pool and store stand in for a process restart.
    let reopened = PgJournalStore::new(
        kyrbeis_pg::connect(&crate::common::require_db::database_url())
            .await
            .expect("reconnect"),
    );
    let tip = reopened.load_tip(&id).await.expect("load tip");
    assert_eq!(tip.id(), &id);
    assert_eq!(tip.next_seq(), 0);
    assert_eq!(tip.next_height(), 0);
    let names: Vec<&str> = tip.tables().iter().map(|t| t.as_str()).collect();
    assert_eq!(names, vec!["invoices", "notes"]);
}

#[tokio::test]
async fn empty_and_inverted_ranges_return_nothing() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let store = PgJournalStore::new(pool);
    let id = fresh_ledger();
    store.create_ledger(&id).await.expect("create ledger");
    assert!(store.revisions(&id, 3..3).await.expect("empty").is_empty());
    #[allow(clippy::reversed_empty_ranges)]
    let inverted = 5..2;
    assert!(
        store
            .revisions(&id, inverted)
            .await
            .expect("inverted")
            .is_empty()
    );
    assert!(
        store
            .revisions(&id, 0..100)
            .await
            .expect("clamped")
            .is_empty()
    );
}

// The catalog lists every ledger id the database holds, ascending.
#[tokio::test]
async fn catalog_lists_created_ledgers_in_order() {
    let Some(pool) = crate::common::test_pool().await else {
        return;
    };
    let store = kyrbeis_pg::PgJournalStore::new(pool.clone());
    let (a, b) = (crate::common::fresh_ledger(), crate::common::fresh_ledger());
    for l in [&b, &a] {
        kyrbeis_ledger::JournalStore::create_ledger(&store, l)
            .await
            .expect("ledger");
    }
    let ids = kyrbeis_pg::PgCatalog::new(pool)
        .list_ledger_ids()
        .await
        .expect("ids");
    assert!(ids.windows(2).all(|w| w[0] <= w[1]), "ascending");
    assert!(ids.contains(&a) && ids.contains(&b));
}

#[tokio::test]
async fn latest_revision_is_the_newest_row_even_when_deleted() {
    let Some(pool) = test_pool().await else {
        return;
    };
    let store = PgJournalStore::new(pool);
    let id = fresh_ledger();
    store.create_ledger(&id).await.expect("create ledger");
    let t = table("invoices");
    store
        .create_table(&id, &t, &created("invoices"))
        .await
        .expect("table");
    let mut update = put_new("invoices", 1);
    update.expected_version = Some(Version(0));
    let mut delete = put_new("invoices", 1);
    delete.expected_version = Some(Version(1));
    delete.op = WriteOp::Delete;
    for write in [put_new("invoices", 1), update, delete] {
        let block = store
            .load_tip(&id)
            .await
            .expect("tip")
            .commit_block(&[write])
            .expect("block");
        store
            .append_block(&id, &block, &block.events)
            .await
            .expect("append");
    }
    let latest = store
        .latest_revision(&id, &t, &doc_id(1))
        .await
        .expect("latest");
    let latest = latest.expect("a revision");
    assert_eq!((latest.version, latest.deleted), (Version(2), true));
    let none = store
        .latest_revision(&id, &t, &doc_id(2))
        .await
        .expect("latest");
    assert_eq!(none, None);
}
