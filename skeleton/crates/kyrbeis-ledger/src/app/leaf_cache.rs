// A `JournalStore` wrapper that keeps the leaf hashes of the last few tree sizes.
// The journal is append-only, so the first N leaves of a ledger never change.
use super::error::AppError;
use super::memory::lock;
use super::ports::JournalStore;
use crate::domain::journal::{
    CommittedBlock, DocumentId, JournalEvent, LedgerId, LedgerTip, RevisionRecord, RevisionSeq,
    TableName,
};
use crate::domain::merkle::Hash;
use std::ops::Range;
use std::sync::Mutex;

/// Most recently used first.
type Entries = Vec<((LedgerId, u64), Vec<Hash>)>;

/// Forwards every call to `inner`; `leaf_hashes(0..n)` is answered from memory
/// when `n` leaves were read before. Holds at most `capacity` tree sizes.
pub struct CachedLeaves<S> {
    inner: S,
    capacity: usize,
    entries: Mutex<Entries>,
}

impl<S> CachedLeaves<S> {
    pub fn new(inner: S, capacity: usize) -> Self {
        Self {
            inner,
            capacity,
            entries: Mutex::new(Vec::new()),
        }
    }

    /// The cached leaves for `key`, moved to the front.
    fn take(&self, key: &(LedgerId, u64)) -> Result<Option<Vec<Hash>>, AppError> {
        let mut e = lock(&self.entries)?;
        let Some(i) = e.iter().position(|(k, _)| k == key) else {
            return Ok(None);
        };
        let entry = e.remove(i);
        let leaves = entry.1.clone();
        e.insert(0, entry);
        Ok(Some(leaves))
    }

    /// Stores `leaves` at the front, dropping the least recently used past `capacity`.
    fn keep(&self, key: (LedgerId, u64), leaves: Vec<Hash>) -> Result<(), AppError> {
        let mut e = lock(&self.entries)?;
        e.retain(|(k, _)| k != &key);
        e.insert(0, (key, leaves));
        e.truncate(self.capacity);
        Ok(())
    }
}

impl<S: JournalStore> JournalStore for CachedLeaves<S> {
    async fn create_ledger(&self, id: &LedgerId) -> Result<(), AppError> {
        self.inner.create_ledger(id).await
    }
    async fn load_tip(&self, id: &LedgerId) -> Result<LedgerTip, AppError> {
        self.inner.load_tip(id).await
    }
    async fn create_table(
        &self,
        id: &LedgerId,
        table: &TableName,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.inner.create_table(id, table, events).await
    }
    async fn append_block(
        &self,
        id: &LedgerId,
        block: &CommittedBlock,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.inner.append_block(id, block, events).await
    }
    async fn revisions(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        self.inner.revisions(id, range).await
    }
    async fn leaf_hashes(&self, id: &LedgerId, range: Range<u64>) -> Result<Vec<Hash>, AppError> {
        if range.start != 0 {
            return self.inner.leaf_hashes(id, range).await;
        }
        let key = (id.clone(), range.end);
        if let Some(hit) = self.take(&key)? {
            return Ok(hit);
        }
        let leaves = self.inner.leaf_hashes(id, range).await?;
        // A short read means the ledger has fewer leaves yet; it would go stale.
        if leaves.len() as u64 == key.1 {
            self.keep(key, leaves.clone())?;
        }
        Ok(leaves)
    }
    async fn revisions_lenient(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError> {
        self.inner.revisions_lenient(id, range).await
    }
    async fn document_revisions(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &DocumentId,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        self.inner.document_revisions(ledger, table, doc).await
    }
    async fn latest_revision(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &DocumentId,
    ) -> Result<Option<RevisionRecord>, AppError> {
        self.inner.latest_revision(ledger, table, doc).await
    }
}
