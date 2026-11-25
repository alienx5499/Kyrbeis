//! Digest listing, proofs and head read only what they need: no full rows for
//! a ledger check or a proof, and the journal at most once per head request.
use kyrbeis_ledger::app::{
    CommitBlock, CreateLedger, CreateTable, IssueDigest, MemoryClock, MemoryDigestStore, MemoryIds,
    MemoryJournalStore, commit_block, create_ledger, create_table, get_document, get_head,
    issue_digest, list_digests_checked, prove_consistency, prove_inclusion,
};
use kyrbeis_ledger::domain::journal::{
    CommittedBlock, DigestId, DocumentId, DocumentWrite, JournalEvent, LedgerId, LedgerTip,
    RevisionMeta, RevisionRecord, RevisionSeq, TableName, Version, WriteOp,
};
use kyrbeis_ledger::{AppError, Hash, JournalStore};
use serde_json::json;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Counts full rows handed out, `load_tip` calls and leaf hashes handed out.
/// Clones share the counters, so a clone can be moved into a wrapper.
#[derive(Clone, Default)]
pub(crate) struct Counting {
    pub(crate) inner: MemoryJournalStore,
    rows: Arc<AtomicU64>,
    tips: Arc<AtomicU64>,
    hashes: Arc<AtomicU64>,
}

fn add(c: &AtomicU64, n: usize) {
    c.fetch_add(n as u64, Ordering::SeqCst);
}

impl Counting {
    pub(crate) fn reset(&self) {
        for c in [&self.rows, &self.tips, &self.hashes] {
            c.store(0, Ordering::SeqCst);
        }
    }
    pub(crate) fn seen(&self) -> (u64, u64, u64) {
        let g = |c: &AtomicU64| c.load(Ordering::SeqCst);
        (g(&self.rows), g(&self.tips), g(&self.hashes))
    }
}

impl JournalStore for Counting {
    async fn create_ledger(&self, id: &LedgerId) -> Result<(), AppError> {
        self.inner.create_ledger(id).await
    }
    async fn load_tip(&self, id: &LedgerId) -> Result<LedgerTip, AppError> {
        add(&self.tips, 1);
        self.inner.load_tip(id).await
    }
    async fn create_table(
        &self,
        id: &LedgerId,
        t: &TableName,
        e: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.inner.create_table(id, t, e).await
    }
    async fn append_block(
        &self,
        id: &LedgerId,
        b: &CommittedBlock,
        e: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.inner.append_block(id, b, e).await
    }
    async fn revisions(
        &self,
        id: &LedgerId,
        r: Range<u64>,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        let rows = self.inner.revisions(id, r).await?;
        add(&self.rows, rows.len());
        Ok(rows)
    }
    async fn leaf_hashes(&self, id: &LedgerId, r: Range<u64>) -> Result<Vec<Hash>, AppError> {
        let hashes = self.inner.leaf_hashes(id, r).await?;
        add(&self.hashes, hashes.len());
        Ok(hashes)
    }
    async fn revisions_lenient(
        &self,
        id: &LedgerId,
        r: Range<u64>,
    ) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError> {
        let (rows, bad) = self.inner.revisions_lenient(id, r).await?;
        add(&self.rows, rows.len());
        Ok((rows, bad))
    }
    async fn document_revisions(
        &self,
        l: &LedgerId,
        t: &TableName,
        d: &DocumentId,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        let rows = self.inner.document_revisions(l, t, d).await?;
        add(&self.rows, rows.len());
        Ok(rows)
    }
    async fn latest_revision(
        &self,
        l: &LedgerId,
        t: &TableName,
        d: &DocumentId,
    ) -> Result<Option<RevisionRecord>, AppError> {
        let row = self.inner.latest_revision(l, t, d).await?;
        add(&self.rows, usize::from(row.is_some()));
        Ok(row)
    }
}

fn doc(n: u64) -> DocumentId {
    DocumentId::new(&format!("00000000-0000-4000-8000-{n:012}")).expect("doc")
}

fn table() -> TableName {
    TableName::new("invoices").expect("table")
}

fn put(n: u64) -> DocumentWrite {
    DocumentWrite {
        table: table(),
        document_id: doc(n),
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

/// A ledger of `n` one-revision blocks, with a digest after the first block and one at the end.
pub(crate) async fn ledger(
    s: &Counting,
    d: &MemoryDigestStore,
    n: u64,
) -> (LedgerId, DigestId, DigestId) {
    let (clock, ids) = (MemoryClock::default(), MemoryIds::default());
    let l = create_ledger(s, &ids, CreateLedger { name: "b".into() })
        .await
        .expect("ledger");
    let t = CreateTable {
        ledger: l.clone(),
        name: "invoices".into(),
    };
    create_table(s, t).await.expect("table");
    let mut digests = Vec::new();
    for i in 0..n {
        let c = CommitBlock {
            ledger: l.clone(),
            writes: vec![put(i)],
        };
        commit_block(s, c).await.expect("commit");
        if i == 0 || i + 1 == n {
            let cmd = IssueDigest { ledger: l.clone() };
            digests.push(issue_digest(s, d, &clock, &ids, cmd).await.expect("digest"));
        }
    }
    s.reset();
    (l, digests[0].clone(), digests[1].clone())
}

#[tokio::test]
async fn digest_list_reads_no_rows() {
    let (s, d) = (Counting::default(), MemoryDigestStore::default());
    let (l, _, _) = ledger(&s, &d, 6).await;
    assert_eq!(list_digests_checked(&s, &d, &l).await.unwrap().len(), 2);
    assert_eq!(s.seen(), (0, 0, 0));
    let unknown = LedgerId::new("nope".to_string());
    assert_eq!(
        list_digests_checked(&s, &d, &unknown).await,
        Err(AppError::UnknownLedger)
    );
}

#[tokio::test]
async fn proofs_read_leaf_hashes_only() {
    let (s, d) = (Counting::default(), MemoryDigestStore::default());
    let (l, old, new) = ledger(&s, &d, 6).await;
    prove_inclusion(&s, &d, &l, 3, &new)
        .await
        .expect("inclusion");
    assert_eq!(s.seen(), (0, 0, 6));
    s.reset();
    prove_consistency(&s, &d, &l, &old, &new)
        .await
        .expect("consistency");
    assert_eq!(s.seen(), (0, 0, 6));
}

#[tokio::test]
async fn head_reads_one_document_and_the_hashes_once() {
    let (s, d) = (Counting::default(), MemoryDigestStore::default());
    let (l, old, new) = ledger(&s, &d, 6).await;
    let head = get_head(&s, &d, &l, &table(), &doc(4), &new).await.unwrap();
    let head = head.expect("revision at the tip");
    prove_inclusion(&s, &d, &l, head.seq.0, &new)
        .await
        .expect("proof");
    assert_eq!(s.seen(), (1, 0, 6), "one history row, no tip, hashes once");
    let missing = get_head(&s, &d, &l, &table(), &doc(4), &old).await.unwrap();
    assert_eq!(missing, None, "no revision of the document at the old tip");
    let unknown = DigestId::new("nope".to_string());
    assert_eq!(
        get_head(&s, &d, &l, &table(), &doc(4), &unknown).await,
        Err(AppError::UnknownDigest)
    );
    let no_ledger = LedgerId::new("nope".to_string());
    assert_eq!(
        get_head(&s, &d, &no_ledger, &table(), &doc(4), &new).await,
        Err(AppError::UnknownLedger)
    );
}

#[tokio::test]
async fn document_reads_only_the_newest_revision() {
    let (s, d) = (Counting::default(), MemoryDigestStore::default());
    let (l, _, _) = ledger(&s, &d, 2).await;
    for v in 0..2 {
        let mut w = put(0);
        w.expected_version = Some(Version(v));
        let c = CommitBlock {
            ledger: l.clone(),
            writes: vec![w],
        };
        commit_block(&s, c).await.expect("commit");
    }
    s.reset();
    let current = get_document(&s, &l, &table(), &doc(0)).await.unwrap();
    assert_eq!(current.expect("document").version, Version(2));
    assert_eq!(s.seen(), (1, 0, 0), "one row for three revisions");
    let no_ledger = LedgerId::new("nope".to_string());
    assert_eq!(
        get_document(&s, &no_ledger, &table(), &doc(0)).await,
        Err(AppError::UnknownLedger)
    );
}
