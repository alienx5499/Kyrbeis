//! Full trait impls over the memory stores that count read and write calls.
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::{AnchorStore, BitcoinHeaders};
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::domain::journal::{
    CommittedBlock, Digest, DigestId, JournalEvent, LedgerId, LedgerTip, RevisionRecord, TableName,
};
use kyrbeis_ledger::{AppError, DigestStore, JournalStore};
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Default)]
pub struct Counts {
    reads: Arc<AtomicU64>,
    writes: Arc<AtomicU64>,
}

impl Counts {
    pub fn reads(&self) -> u64 {
        self.reads.load(Ordering::SeqCst)
    }
    pub fn writes(&self) -> u64 {
        self.writes.load(Ordering::SeqCst)
    }
    fn read(&self) {
        self.reads.fetch_add(1, Ordering::SeqCst);
    }
    fn write(&self) {
        self.writes.fetch_add(1, Ordering::SeqCst);
    }
}

pub struct Counting<S> {
    pub inner: S,
    pub counts: Counts,
}

impl<S> Counting<S> {
    pub fn new(inner: S) -> Self {
        Self {
            inner,
            counts: Counts::default(),
        }
    }
}

impl<S: JournalStore> JournalStore for Counting<S> {
    async fn create_ledger(&self, id: &LedgerId) -> Result<(), AppError> {
        self.counts.write();
        self.inner.create_ledger(id).await
    }
    async fn load_tip(&self, id: &LedgerId) -> Result<LedgerTip, AppError> {
        self.counts.read();
        self.inner.load_tip(id).await
    }
    async fn create_table(
        &self,
        id: &LedgerId,
        table: &TableName,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.counts.write();
        self.inner.create_table(id, table, events).await
    }
    async fn append_block(
        &self,
        id: &LedgerId,
        block: &CommittedBlock,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.counts.write();
        self.inner.append_block(id, block, events).await
    }
    async fn revisions(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        self.counts.read();
        self.inner.revisions(id, range).await
    }
    async fn revisions_lenient(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<
        (
            Vec<RevisionRecord>,
            Vec<kyrbeis_ledger::domain::journal::RevisionSeq>,
        ),
        AppError,
    > {
        self.counts.read();
        self.inner.revisions_lenient(id, range).await
    }
    async fn document_revisions(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &kyrbeis_ledger::domain::journal::DocumentId,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        self.counts.read();
        self.inner.document_revisions(ledger, table, doc).await
    }
}

impl<S: DigestStore> DigestStore for Counting<S> {
    async fn save(
        &self,
        ledger: &LedgerId,
        id: &DigestId,
        digest: &Digest,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.counts.write();
        self.inner.save(ledger, id, digest, events).await
    }
    async fn list(&self, ledger: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError> {
        self.counts.read();
        self.inner.list(ledger).await
    }
    async fn get(&self, ledger: &LedgerId, id: &DigestId) -> Result<Option<Digest>, AppError> {
        self.counts.read();
        self.inner.get(ledger, id).await
    }
}

impl<S: AnchorStore> AnchorStore for Counting<S> {
    async fn get(&self, id: &DigestId) -> Result<Option<Anchor>, AnchoringError> {
        self.counts.read();
        self.inner.get(id).await
    }
    async fn get_many(&self, ids: &[DigestId]) -> Result<Vec<Anchor>, AnchoringError> {
        self.counts.read();
        self.inner.get_many(ids).await
    }
    async fn save(&self, a: &Anchor, expected_version: Option<u64>) -> Result<(), AnchoringError> {
        self.counts.write();
        self.inner.save(a, expected_version).await
    }
    async fn list_pending(&self, limit: u32) -> Result<Vec<Anchor>, AnchoringError> {
        self.counts.read();
        self.inner.list_pending(limit).await
    }
    async fn last_submitted_at(&self, ledger: &LedgerId) -> Result<Option<u64>, AnchoringError> {
        self.counts.read();
        self.inner.last_submitted_at(ledger).await
    }
}

impl<S: Mirror> Mirror for Counting<S> {
    async fn publish(&self, entry: &MirrorEntry) -> Result<(), AppError> {
        self.counts.write();
        self.inner.publish(entry).await
    }
    async fn entries(&self, ledger: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        self.counts.read();
        self.inner.entries(ledger).await
    }
}

impl<S: BitcoinHeaders> BitcoinHeaders for Counting<S> {
    async fn header(&self, height: u64) -> Result<Option<BlockHeader>, AnchoringError> {
        self.counts.read();
        self.inner.header(height).await
    }
}
