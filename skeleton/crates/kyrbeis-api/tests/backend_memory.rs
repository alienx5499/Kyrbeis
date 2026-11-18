// proves API-1.5, API-2.3, API-2.4: the memory wiring serves the whole Backend
// trait through `dyn Backend`, and requests become journal writes.
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_api::backend::{Backend, LedgerReads, LedgerWrites, LoopPasses, Verify};
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::requests::{BlockRequest, WriteRequest};
use kyrbeis_ledger::domain::journal::{DigestId, JournalError, LedgerId, Version};
use kyrbeis_ledger::{AppError, verify_consistency, verify_inclusion};
use serde_json::json;

fn doc() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn put(table: &str, id: &str, data: serde_json::Value, expected: Option<u64>) -> BlockRequest {
    let mut v = json!({"table": table, "document_id": id, "op": "put", "data": data, "actor": "tester", "reason": "r"});
    if let Some(e) = expected {
        v["expected_version"] = json!(e);
    }
    serde_json::from_value(json!({"writes": [v]})).expect("valid block request")
}

async fn ledger_with_table(b: &dyn Backend) -> LedgerId {
    let l = b.create_ledger("books".into()).await.expect("ledger");
    b.create_table(&l, "invoices".into()).await.expect("table");
    l
}

#[tokio::test]
async fn write_then_read_document_and_history() {
    let b = MemoryWiring::new();
    let l = ledger_with_table(&b).await;
    let id = doc();
    b.commit_block(&l, put("invoices", &id, json!({"n": 1}), None))
        .await
        .unwrap();
    b.commit_block(&l, put("invoices", &id, json!({"n": 2}), Some(0)))
        .await
        .unwrap();
    let hist = b.get_history(&l, "invoices", &id).await.unwrap();
    assert_eq!(hist.len(), 2);
    assert_eq!(hist[1].version, Version(1));
    let cur = b
        .get_document(&l, "invoices", &id)
        .await
        .unwrap()
        .expect("current");
    assert_eq!(cur.version, Version(1));
    let missing = b.get_document(&l, "invoices", &doc()).await.unwrap();
    assert!(missing.is_none());
}

#[tokio::test]
async fn delete_request_adds_a_revision_and_hides_the_document() {
    let b = MemoryWiring::new();
    let l = ledger_with_table(&b).await;
    let id = doc();
    b.commit_block(&l, put("invoices", &id, json!({"n": 1}), None))
        .await
        .unwrap();
    let del: BlockRequest = serde_json::from_value(json!({"writes": [
        {"table": "invoices", "document_id": id, "op": "delete", "expected_version": 0, "actor": "tester"}]}))
    .unwrap();
    b.commit_block(&l, del).await.unwrap();
    assert!(b.get_document(&l, "invoices", &id).await.unwrap().is_none());
    assert_eq!(b.get_history(&l, "invoices", &id).await.unwrap().len(), 2);
}

#[tokio::test]
async fn bad_input_maps_to_journal_errors() {
    let b = MemoryWiring::new();
    let l = ledger_with_table(&b).await;
    let bad_id = b
        .commit_block(&l, put("invoices", "not-a-uuid", json!({}), None))
        .await;
    assert!(matches!(
        bad_id,
        Err(AppError::Journal(JournalError::Hash(_)))
    ));
    let bad_table = b
        .commit_block(&l, put("Bad Table", &doc(), json!({}), None))
        .await;
    assert_eq!(
        bad_table,
        Err(AppError::Journal(JournalError::InvalidTableName))
    );
    let id = doc();
    b.commit_block(&l, put("invoices", &id, json!({}), None))
        .await
        .unwrap();
    let conflict = b
        .commit_block(&l, put("invoices", &id, json!({}), Some(7)))
        .await;
    assert_eq!(
        conflict,
        Err(AppError::Journal(JournalError::VersionConflict))
    );
    let unknown = b
        .create_table(&LedgerId::new("nope".into()), "t".into())
        .await;
    assert_eq!(unknown, Err(AppError::UnknownLedger));
}

#[tokio::test]
async fn digests_are_listed_and_proofs_verify() {
    let b = MemoryWiring::new();
    let l = ledger_with_table(&b).await;
    for n in 0..3 {
        b.commit_block(&l, put("invoices", &doc(), json!({"n": n}), None))
            .await
            .unwrap();
    }
    let d1 = b.issue_digest(&l).await.unwrap();
    b.commit_block(&l, put("invoices", &doc(), json!({"n": 9}), None))
        .await
        .unwrap();
    let d2 = b.issue_digest(&l).await.unwrap();
    let listed = b.list_digests(&l).await.unwrap();
    assert_eq!(listed.len(), 2);
    let root1 = listed.iter().find(|(i, _)| *i == d1).unwrap().1.clone();
    let root2 = listed.iter().find(|(i, _)| *i == d2).unwrap().1.clone();
    let (proof, leaf) = b.prove_inclusion(&l, 1, &d1).await.unwrap();
    assert!(verify_inclusion(&leaf, &proof, &root1.root));
    let cons = b.prove_consistency(&l, &d1, &d2).await.unwrap();
    assert!(verify_consistency(&root1.root, &root2.root, &cons));
    let out = b.prove_inclusion(&l, root1.tree_size, &d1).await;
    assert_eq!(out.map(|_| ()), Err(AppError::ProofOutOfRange));
    let unknown = b.prove_inclusion(&l, 0, &DigestId::new("x".into())).await;
    assert_eq!(unknown.map(|_| ()), Err(AppError::UnknownDigest));
}

#[tokio::test]
async fn anchor_lookup_is_scoped_to_the_ledger() {
    let b = MemoryWiring::new();
    let l = ledger_with_table(&b).await;
    b.commit_block(&l, put("invoices", &doc(), json!({}), None))
        .await
        .unwrap();
    let d = b.issue_digest(&l).await.unwrap();
    assert!(b.get_anchor(&l, &d).await.unwrap().is_none());
    let anchor = Anchor {
        digest_id: d.clone(),
        ledger: l.clone(),
        root: [7; 32],
        state: AnchorState::Requested,
        version: 0,
        attempts: 0,
        requested_at: 1,
        submitted_at: None,
        last_error: None,
    };
    b.anchors.save(&anchor, None).await.unwrap();
    assert_eq!(b.get_anchor(&l, &d).await.unwrap(), Some(anchor));
    let other = b.create_ledger("other".into()).await.unwrap();
    assert!(b.get_anchor(&other, &d).await.unwrap().is_none());
}

#[tokio::test]
async fn verify_is_clean_and_unknown_ledger_is_an_error() {
    let b = MemoryWiring::new();
    let l = ledger_with_table(&b).await;
    b.commit_block(&l, put("invoices", &doc(), json!({}), None))
        .await
        .unwrap();
    b.issue_digest(&l).await.unwrap();
    let report = b.verify(&l).await.expect("report");
    assert!(report.clean());
    let err = b.verify(&LedgerId::new("nope".into())).await;
    assert!(err.is_err());
}

#[tokio::test]
async fn catalog_lists_created_ledgers() {
    let b = MemoryWiring::new();
    assert!(b.ledger_ids().await.unwrap().is_empty());
    let a = b.create_ledger("a".into()).await.unwrap();
    let c = b.create_ledger("c".into()).await.unwrap();
    assert_eq!(b.ledger_ids().await.unwrap(), vec![a, c]);
}

#[test]
fn request_shapes_are_checked() {
    let ok =
        json!({"table": "t", "document_id": doc(), "op": "put", "data": {"a": 1}, "actor": "x"});
    assert!(serde_json::from_value::<WriteRequest>(ok).is_ok());
    let no_data = json!({"table": "t", "document_id": doc(), "op": "put", "actor": "x"});
    assert!(serde_json::from_value::<WriteRequest>(no_data).is_err());
    let bad_op = json!({"table": "t", "document_id": doc(), "op": "upsert", "actor": "x"});
    assert!(serde_json::from_value::<WriteRequest>(bad_op).is_err());
    let no_actor = json!({"table": "t", "document_id": doc(), "op": "delete"});
    assert!(serde_json::from_value::<WriteRequest>(no_actor).is_err());
    let del = json!({"table": "t", "document_id": doc(), "op": "delete", "actor": "x"});
    let w: WriteRequest = serde_json::from_value(del).unwrap();
    let write = w.into_write("2026-01-01T00:00:00Z").unwrap();
    assert_eq!(write.meta.at, "2026-01-01T00:00:00Z");
    assert_eq!(write.op, kyrbeis_ledger::domain::journal::WriteOp::Delete);
}
