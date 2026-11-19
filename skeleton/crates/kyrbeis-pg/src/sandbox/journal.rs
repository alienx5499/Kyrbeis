//! Store wrappers for the sandbox. They forward to the real stores and pass
//! an empty event slice, so nothing reaches an outbox (S5.1).
use crate::{PgDigestStore, PgJournalStore};
use kyrbeis_ledger::domain::journal::{
    CommittedBlock, Digest, DigestId, DocumentId, JournalEvent, LedgerId, LedgerTip,
    RevisionRecord, RevisionSeq, TableName,
};
use kyrbeis_ledger::{AppError, DigestStore, Hash, JournalStore};
use sqlx::PgPool;
use std::ops::Range;

/// `JournalStore` over a pool whose search path is the sandbox schema.
#[derive(Clone)]
pub struct SandboxJournal {
    inner: PgJournalStore,
}

impl SandboxJournal {
    pub fn new(pool: PgPool) -> Self {
        Self {
            inner: PgJournalStore::new(pool),
        }
    }
}

impl JournalStore for SandboxJournal {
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
        _events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.inner.create_table(id, table, &[]).await
    }
    async fn append_block(
        &self,
        id: &LedgerId,
        block: &CommittedBlock,
        _events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.inner.append_block(id, block, &[]).await
    }
    async fn revisions(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        self.inner.revisions(id, range).await
    }
    async fn leaf_hashes(&self, id: &LedgerId, range: Range<u64>) -> Result<Vec<Hash>, AppError> {
        self.inner.leaf_hashes(id, range).await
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
}

/// `DigestStore` over a pool whose search path is the sandbox schema.
#[derive(Clone)]
pub struct SandboxDigests {
    inner: PgDigestStore,
}

impl SandboxDigests {
    pub fn new(pool: PgPool) -> Self {
        Self {
            inner: PgDigestStore::new(pool),
        }
    }
}

impl DigestStore for SandboxDigests {
    async fn save(
        &self,
        ledger: &LedgerId,
        id: &DigestId,
        digest: &Digest,
        _events: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.inner.save(ledger, id, digest, &[]).await
    }
    async fn list(&self, ledger: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError> {
        self.inner.list(ledger).await
    }
    async fn get(&self, ledger: &LedgerId, id: &DigestId) -> Result<Option<Digest>, AppError> {
        self.inner.get(ledger, id).await
    }
}
