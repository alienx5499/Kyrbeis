// Use cases that left the HTTP crate (structure-cleanup S3), over the memory adapters.
use kyrbeis_ledger::app::{
    AppError, CommitBlock, CreateLedger, CreateTable, DigestStore, IssueDigest, MemoryClock,
    MemoryDigestStore, MemoryIds, MemoryJournalStore, commit_block, create_ledger, create_table,
    digest_if_behind, get_head, issue_digest, list_digests_checked,
};
use kyrbeis_ledger::domain::journal::{
    DigestId, DocumentId, DocumentWrite, LedgerId, RevisionMeta, TableName, Version, WriteOp,
};
use serde_json::json;

const DOC: &str = "00000000-0000-4000-8000-000000000001";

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

fn table() -> TableName {
    TableName::new("invoices").expect("table")
}

fn doc() -> DocumentId {
    DocumentId::new(DOC).expect("doc")
}

fn put(expected: Option<Version>, n: i64) -> DocumentWrite {
    DocumentWrite {
        table: table(),
        document_id: doc(),
        expected_version: expected,
        op: WriteOp::Put {
            data: json!({ "n": n }),
        },
        meta: RevisionMeta {
            actor: "a".into(),
            reason: None,
            at: "2026-01-01T00:00:00Z".into(),
        },
    }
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

async fn commit(w: &World, ledger: &LedgerId, write: DocumentWrite) {
    commit_block(
        &w.store,
        CommitBlock {
            ledger: ledger.clone(),
            writes: vec![write],
        },
    )
    .await
    .expect("commit");
}

async fn digest(w: &World, ledger: &LedgerId) -> DigestId {
    issue_digest(
        &w.store,
        &w.digests,
        &w.clock,
        &w.ids,
        IssueDigest {
            ledger: ledger.clone(),
        },
    )
    .await
    .expect("digest")
}

// proves S3.1: the head is the newest revision with seq <= tip_seq of the digest.
#[tokio::test]
async fn get_head_respects_tip_seq() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    commit(&w, &ledger, put(None, 1)).await;
    let d = digest(&w, &ledger).await;
    commit(&w, &ledger, put(Some(Version(0)), 2)).await;
    let head = get_head(&w.store, &w.digests, &ledger, &table(), &doc(), &d)
        .await
        .expect("head")
        .expect("a revision at the digest");
    assert_eq!(head.seq.0, 0);
    assert_eq!(head.version, Version(0));
    let missing = DigestId::new("nope".to_string());
    let r = get_head(&w.store, &w.digests, &ledger, &table(), &doc(), &missing).await;
    assert_eq!(r, Err(AppError::UnknownDigest));
    let other = DocumentId::new("00000000-0000-4000-8000-000000000002").expect("doc");
    let none = get_head(&w.store, &w.digests, &ledger, &table(), &other, &d).await;
    assert_eq!(none, Ok(None));
}

// proves S3.2: a digest is issued only when revisions lie after the newest digest's tip.
#[tokio::test]
async fn digest_if_behind_skips_when_current() {
    let w = world();
    let ledger = ledger_with_table(&w).await;
    let run = || digest_if_behind(&w.store, &w.digests, &w.clock, &w.ids, &ledger);
    assert_eq!(run().await, Ok(None), "no revisions, nothing to cover");
    commit(&w, &ledger, put(None, 1)).await;
    let id = run().await.expect("run").expect("behind, so one digest");
    assert_eq!(w.digests.list(&ledger).await.expect("list").len(), 1);
    assert_eq!(run().await, Ok(None), "current, so skipped");
    assert_eq!(w.digests.list(&ledger).await.expect("list").len(), 1);
    commit(&w, &ledger, put(Some(Version(0)), 2)).await;
    let next = run().await.expect("run").expect("behind again");
    assert_ne!(id, next);
    assert_eq!(w.digests.list(&ledger).await.expect("list").len(), 2);
}

// proves S3.3: an unknown ledger is an error, not an empty list.
#[tokio::test]
async fn unknown_ledger_is_not_empty() {
    let w = world();
    let ghost = LedgerId::new("ghost".to_string());
    let r = list_digests_checked(&w.store, &w.digests, &ghost).await;
    assert_eq!(r, Err(AppError::UnknownLedger));
    let ledger = ledger_with_table(&w).await;
    let known = list_digests_checked(&w.store, &w.digests, &ledger).await;
    assert_eq!(known, Ok(vec![]));
}
