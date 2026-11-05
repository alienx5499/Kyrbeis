// Examples for the proof query handlers over the memory adapters (task 5.3).
use kyrbeis_ledger::app::{
    AppError, CommitBlock, CreateLedger, CreateTable, IssueDigest, MemoryClock, MemoryDigestStore,
    MemoryIds, MemoryJournalStore, commit_block, create_ledger, create_table, get_digest,
    issue_digest, prove_consistency, prove_inclusion,
};
use kyrbeis_ledger::domain::journal::{
    DigestId, DocumentId, DocumentWrite, LedgerId, RevisionMeta, TableName, WriteOp,
};
use kyrbeis_ledger::domain::merkle::{verify_consistency, verify_inclusion};
use serde_json::json;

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

fn put_new(n: u64) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new("invoices").expect("table"),
        document_id: DocumentId::new(&format!("00000000-0000-4000-8000-{n:012}")).expect("doc"),
        expected_version: None,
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

async fn new_ledger(w: &World) -> LedgerId {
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

/// Commits `count` single-write blocks starting at document number `from`.
async fn commit_n(w: &World, ledger: &LedgerId, from: u64, count: u64) {
    for n in from..from + count {
        commit_block(
            &w.store,
            CommitBlock {
                ledger: ledger.clone(),
                writes: vec![put_new(n)],
            },
        )
        .await
        .expect("commit");
    }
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

// proves JRN-16.1: every inclusion proof verifies against its digest root.
#[tokio::test]
async fn inclusion_proof_verifies_for_every_seq() {
    let w = world();
    let ledger = new_ledger(&w).await;
    commit_n(&w, &ledger, 1, 5).await;
    let id = digest(&w, &ledger).await;
    let d = get_digest(&w.digests, &ledger, &id).await.expect("get");
    for seq in 0..d.tree_size {
        let (proof, leaf) = prove_inclusion(&w.store, &w.digests, &ledger, seq, &id)
            .await
            .expect("proof");
        assert_eq!((proof.leaf_index, proof.tree_size), (seq, d.tree_size));
        assert!(verify_inclusion(&leaf, &proof, &d.root));
    }
}

// proves JRN-16.2: a consistency proof verifies between two digests.
#[tokio::test]
async fn consistency_proof_verifies_between_digests() {
    let w = world();
    let ledger = new_ledger(&w).await;
    commit_n(&w, &ledger, 1, 3).await;
    let old = digest(&w, &ledger).await;
    commit_n(&w, &ledger, 4, 4).await;
    let new = digest(&w, &ledger).await;
    let (od, nd) = (
        get_digest(&w.digests, &ledger, &old).await.expect("old"),
        get_digest(&w.digests, &ledger, &new).await.expect("new"),
    );
    let proof = prove_consistency(&w.store, &w.digests, &ledger, &old, &new)
        .await
        .expect("proof");
    assert_eq!(
        (proof.old_size, proof.new_size),
        (od.tree_size, nd.tree_size)
    );
    assert!(verify_consistency(&od.root, &nd.root, &proof));
}

// proves JRN-16.4: an old digest still verifies after more commits.
#[tokio::test]
async fn old_digest_still_verifies_after_more_commits() {
    let w = world();
    let ledger = new_ledger(&w).await;
    commit_n(&w, &ledger, 1, 3).await;
    let old = digest(&w, &ledger).await;
    commit_n(&w, &ledger, 4, 3).await;
    let od = get_digest(&w.digests, &ledger, &old).await.expect("old");
    for seq in 0..od.tree_size {
        let (proof, leaf) = prove_inclusion(&w.store, &w.digests, &ledger, seq, &old)
            .await
            .expect("proof");
        assert!(verify_inclusion(&leaf, &proof, &od.root));
    }
}

// proves JRN-16.3: seq equal to or above tree_size is ProofOutOfRange.
#[tokio::test]
async fn seq_at_or_beyond_tree_size_is_out_of_range() {
    let w = world();
    let ledger = new_ledger(&w).await;
    commit_n(&w, &ledger, 1, 3).await;
    let id = digest(&w, &ledger).await;
    commit_n(&w, &ledger, 4, 2).await; // later revisions must not make seq 3 valid
    for seq in [3, 4, 100, u64::MAX] {
        let r = prove_inclusion(&w.store, &w.digests, &ledger, seq, &id).await;
        assert_eq!(r.err(), Some(AppError::ProofOutOfRange), "seq {seq}");
    }
}

// proves JRN-16.3: old tree_size above new is ProofOutOfRange; old == new works.
#[tokio::test]
async fn consistency_order_and_equal_digests() {
    let w = world();
    let ledger = new_ledger(&w).await;
    commit_n(&w, &ledger, 1, 2).await;
    let old = digest(&w, &ledger).await;
    commit_n(&w, &ledger, 3, 2).await;
    let new = digest(&w, &ledger).await;
    let r = prove_consistency(&w.store, &w.digests, &ledger, &new, &old).await;
    assert_eq!(r.err(), Some(AppError::ProofOutOfRange));
    let same = prove_consistency(&w.store, &w.digests, &ledger, &new, &new)
        .await
        .expect("same");
    let nd = get_digest(&w.digests, &ledger, &new).await.expect("new");
    assert!(same.path.is_empty());
    assert!(verify_consistency(&nd.root, &nd.root, &same));
}

// proves JRN-16.3: an unknown digest is UnknownDigest, for either argument.
#[tokio::test]
async fn unknown_digest_is_refused() {
    let w = world();
    let ledger = new_ledger(&w).await;
    commit_n(&w, &ledger, 1, 2).await;
    let id = digest(&w, &ledger).await;
    let missing = DigestId::new("missing".into());
    let a = prove_inclusion(&w.store, &w.digests, &ledger, 0, &missing).await;
    assert_eq!(a.err(), Some(AppError::UnknownDigest));
    let b = prove_consistency(&w.store, &w.digests, &ledger, &missing, &id).await;
    assert_eq!(b.err(), Some(AppError::UnknownDigest));
    let c = prove_consistency(&w.store, &w.digests, &ledger, &id, &missing).await;
    assert_eq!(c.err(), Some(AppError::UnknownDigest));
}

// proves JRN-16.1, JRN-17.2: proof queries never write.
#[tokio::test]
async fn proofs_leave_writes_unchanged() {
    let w = world();
    let ledger = new_ledger(&w).await;
    commit_n(&w, &ledger, 1, 3).await;
    let a = digest(&w, &ledger).await;
    commit_n(&w, &ledger, 4, 1).await;
    let b = digest(&w, &ledger).await;
    let before = (w.store.writes(), w.digests.writes());
    let events = (w.store.events(&ledger).len(), w.digests.events().len());
    let _ = prove_inclusion(&w.store, &w.digests, &ledger, 0, &a).await;
    let _ = prove_inclusion(&w.store, &w.digests, &ledger, 99, &a).await;
    let _ = prove_consistency(&w.store, &w.digests, &ledger, &a, &b).await;
    let _ = prove_consistency(&w.store, &w.digests, &ledger, &b, &a).await;
    assert_eq!((w.store.writes(), w.digests.writes()), before);
    assert_eq!(
        (w.store.events(&ledger).len(), w.digests.events().len()),
        events
    );
}
