//! One ledger that fails must not stop a loop pass for the ledgers after it.
use kyrbeis_anchoring::app::mirror::Mirror;
use kyrbeis_api::backend::{Backend, LedgerReads, LedgerWrites};
use kyrbeis_api::catalog::Catalog;
use kyrbeis_api::loops::{digest, mirror_sync};
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::requests::BlockRequest;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;
use serde_json::json;

/// A ledger with one revision. Memory ids are `ledger-1`, `ledger-2`, ...
async fn busy_ledger(b: &dyn Backend) -> LedgerId {
    let l = b.create_ledger("books".into()).await.expect("ledger");
    b.create_table(&l, "invoices".into()).await.expect("table");
    let req: BlockRequest = serde_json::from_value(json!({"writes": [
        {"table": "invoices", "document_id": uuid::Uuid::new_v4().to_string(), "op": "put",
         "data": {"n": 1}, "actor": "tester", "reason": "r"}]}))
    .expect("request");
    b.commit_block(&l, req).await.expect("commit");
    l
}

#[tokio::test]
async fn digest_pass_continues_after_a_failing_ledger() {
    let w = MemoryWiring::new();
    let good = busy_ledger(&w).await;
    // Sorts before `ledger-1` and is not in the journal, so its digest fails first.
    let bad = LedgerId::new("a-missing".to_string());
    w.catalog.note_created(&bad);
    assert_eq!(w.catalog.ledger_ids().await.unwrap()[0], bad);

    let out = digest::run(&w.journal, &w.digests, &w.clock, &w.ids, &w.catalog).await;
    assert_eq!(out, Err(AppError::UnknownLedger), "the failure is reported");
    assert_eq!(w.list_digests(&good).await.unwrap().len(), 1);
}

#[tokio::test]
async fn mirror_sync_continues_after_a_failing_ledger() {
    let w = MemoryWiring::new();
    let good = busy_ledger(&w).await;
    w.issue_digest(&good).await.expect("digest");
    // Sorts before `ledger-1`; not a valid mirror file name, so `entries` fails.
    let bad = LedgerId::new("a/bad".to_string());
    w.catalog.note_created(&bad);

    let out = mirror_sync::sync(&w.digests, &w.anchors, &w.mirror, &w.catalog).await;
    assert!(out.is_err(), "the failure is reported");
    assert_eq!(w.mirror.entries(&good).await.unwrap().len(), 1);
}
