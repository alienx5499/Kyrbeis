// Examples for the journal query handlers over the memory adapters (task 5.2).
use kyrbeis_ledger::app::{
    AppError, CommitBlock, CreateLedger, CreateTable, IssueDigest, MemoryClock, MemoryDigestStore,
    MemoryIds, MemoryJournalStore, commit_block, create_ledger, create_table, get_digest,
    get_document, get_history, issue_digest,
};
use kyrbeis_ledger::domain::journal::{
    DigestId, DocumentId, DocumentWrite, LedgerId, RevisionMeta, TableName, Version, WriteOp,
};
use serde_json::json;

const DOC: &str = "00000000-0000-4000-8000-000000000001";
const OTHER: &str = "00000000-0000-4000-8000-000000000002";

struct World {
    store: MemoryJournalStore,
    digests: MemoryDigestStore,
    clock: MemoryClock,
    ids: MemoryIds,
}

fn world() -> World {
    World {
        store: MemoryJournalStore::default(),
        digests: MemoryDigestStore::default(),
        clock: MemoryClock::default(),
        ids: MemoryIds::default(),
    }
}

fn write(doc: &str, expected: Option<Version>, op: WriteOp) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new("invoices").expect("table"),
        document_id: DocumentId::new(doc).expect("doc"),
        expected_version: expected,
        op,
        meta: RevisionMeta {
            actor: "a".into(),
            reason: None,
            at: "2026-01-01T00:00:00Z".into(),
        },
    }
}

fn put(doc: &str, expected: Option<Version>, n: i64) -> DocumentWrite {
    write(
        doc,
        expected,
        WriteOp::Put {
            data: json!({ "n": n }),
        },
    )
}

async fn ledger_with_table(w: &World) -> LedgerId {
    let id = create_ledger(
        &w.store,
        &w.ids,
        CreateLedger {
            name: "books".into(),
        },
    )
    .await
    .expect("ledger");
    create_table(
        &w.store,
        CreateTable {
            ledger: id.clone(),
            name: "invoices".into(),
        },
    )
    .await
    .expect("table");
    id
}

async fn commit(w: &World, ledger: &LedgerId, writes: Vec<DocumentWrite>) {
    commit_block(
        &w.store,
        CommitBlock {
            ledger: ledger.clone(),
            writes,
        },
    )
    .await
    .expect("commit");
}

fn table() -> TableName {
    TableName::new("invoices").expect("table")
}

fn doc(id: &str) -> DocumentId {
    DocumentId::new(id).expect("doc")
}

// proves JRN-15.1, JRN-15.2: history lists every revision in version order; the document is the last.
#[tokio::test]
async fn history_returns_all_revisions_in_order() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    commit(&w, &ledger, vec![put(DOC, None, 1), put(OTHER, None, 9)]).await;
    let first = get_history(&w.store, &ledger, &table(), &doc(DOC))
        .await
        .expect("history");
    assert_eq!(first.len(), 1);
    commit(&w, &ledger, vec![put(DOC, Some(first[0].version), 2)]).await;
    let history = get_history(&w.store, &ledger, &table(), &doc(DOC))
        .await
        .expect("history");
    assert_eq!(history.len(), 2);
    assert!(history[0].version < history[1].version);
    assert!(history[0].seq < history[1].seq);
    assert!(
        history
            .iter()
            .all(|r| r.document_id == doc(DOC) && !r.deleted)
    );
    let current = get_document(&w.store, &ledger, &table(), &doc(DOC))
        .await
        .expect("get");
    assert_eq!(current.as_ref(), history.last());
}

// proves JRN-15.2: a deleted document is None, and its history still lists every revision.
#[tokio::test]
async fn deleted_document_is_none_but_history_is_full() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    commit(&w, &ledger, vec![put(DOC, None, 1)]).await;
    let v1 = get_history(&w.store, &ledger, &table(), &doc(DOC))
        .await
        .expect("h")[0]
        .version;
    commit(&w, &ledger, vec![write(DOC, Some(v1), WriteOp::Delete)]).await;
    let current = get_document(&w.store, &ledger, &table(), &doc(DOC))
        .await
        .expect("get");
    assert_eq!(current, None);
    let history = get_history(&w.store, &ledger, &table(), &doc(DOC))
        .await
        .expect("history");
    assert_eq!(history.len(), 2);
    assert!(!history[0].deleted);
    assert!(history[1].deleted);
}

// proves JRN-15.1, JRN-15.2: an unknown document gives None and an empty history.
#[tokio::test]
async fn unknown_document_is_none_with_empty_history() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    commit(&w, &ledger, vec![put(OTHER, None, 1)]).await;
    let current = get_document(&w.store, &ledger, &table(), &doc(DOC))
        .await
        .expect("get");
    assert_eq!(current, None);
    let history = get_history(&w.store, &ledger, &table(), &doc(DOC))
        .await
        .expect("history");
    assert!(history.is_empty());
}

// proves JRN-15.3: GetDigest returns the digest, or UnknownDigest.
#[tokio::test]
async fn get_digest_returns_digest_or_unknown_digest() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    commit(&w, &ledger, vec![put(DOC, None, 1)]).await;
    let id = issue_digest(
        &w.store,
        &w.digests,
        &w.clock,
        &w.ids,
        IssueDigest {
            ledger: ledger.clone(),
        },
    )
    .await
    .expect("digest");
    let digest = get_digest(&w.digests, &ledger, &id).await.expect("digest");
    assert_eq!(digest.tree_size, 1);
    let missing = DigestId::new("missing".into());
    assert_eq!(
        get_digest(&w.digests, &ledger, &missing).await,
        Err(AppError::UnknownDigest)
    );
}

// proves JRN-17.2: queries leave every writes counter unchanged.
#[tokio::test]
async fn queries_leave_writes_unchanged() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    commit(&w, &ledger, vec![put(DOC, None, 1)]).await;
    let id = issue_digest(
        &w.store,
        &w.digests,
        &w.clock,
        &w.ids,
        IssueDigest {
            ledger: ledger.clone(),
        },
    )
    .await
    .expect("digest");
    let before = (w.store.writes(), w.digests.writes());
    let events = (w.store.events(&ledger).len(), w.digests.events().len());
    let _ = get_document(&w.store, &ledger, &table(), &doc(DOC)).await;
    let _ = get_history(&w.store, &ledger, &table(), &doc(DOC)).await;
    let _ = get_digest(&w.digests, &ledger, &id).await;
    let _ = get_digest(&w.digests, &ledger, &DigestId::new("missing".into())).await;
    assert_eq!((w.store.writes(), w.digests.writes()), before);
    assert_eq!(
        (w.store.events(&ledger).len(), w.digests.events().len()),
        events
    );
}
