// Ports: what the handlers need from storage, time and id generation.
// Native async fn in traits; handlers are generic, so no `dyn` and no Send bound is needed.
#![allow(async_fn_in_trait)]
use super::error::AppError;
use crate::domain::journal::{
    CommittedBlock, Digest, DigestId, JournalEvent, LedgerId, LedgerTip, RevisionRecord, TableName,
};
use std::ops::Range;

/// Storage of ledgers, tables and committed blocks. Each write call stores its
/// events (the outbox) in the same step as the data.
pub trait JournalStore {
    async fn create_ledger(&self, id: &LedgerId) -> Result<(), AppError>;
    /// `UnknownLedger` when the ledger does not exist.
    async fn load_tip(&self, id: &LedgerId) -> Result<LedgerTip, AppError>;
    async fn create_table(
        &self,
        id: &LedgerId,
        table: &TableName,
        events: &[JournalEvent],
    ) -> Result<(), AppError>;
    async fn append_block(
        &self,
        id: &LedgerId,
        block: &CommittedBlock,
        events: &[JournalEvent],
    ) -> Result<(), AppError>;
    /// Records with seq in the half-open range, in seq order, clamped to what exists.
    async fn revisions(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<Vec<RevisionRecord>, AppError>;
}

/// Storage of issued digests.
pub trait DigestStore {
    async fn save(
        &self,
        ledger: &LedgerId,
        id: &DigestId,
        digest: &Digest,
        events: &[JournalEvent],
    ) -> Result<(), AppError>;
    async fn list(&self, ledger: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError>;
    async fn get(&self, ledger: &LedgerId, id: &DigestId) -> Result<Option<Digest>, AppError>;
}

/// Source of the current time as an RFC 3339 UTC string.
pub trait Clock {
    fn now(&self) -> String;
}

/// Source of fresh identifiers.
pub trait IdGenerator {
    fn ledger_id(&self) -> LedgerId;
    fn digest_id(&self) -> DigestId;
}
