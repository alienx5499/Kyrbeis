// In-memory JournalStore with a writes counter and per-ledger event outboxes.
use super::support::lock;
use crate::app::error::AppError;
use crate::app::ports::JournalStore;
use crate::domain::journal::{
    CommittedBlock, DocumentId, JournalError, JournalEvent, LedgerId, LedgerTip, RevisionRecord,
    RevisionSeq, TableName,
};
use crate::domain::merkle::Hash;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct LedgerState {
    tables: BTreeSet<TableName>,
    revisions: Vec<RevisionRecord>,
    next_height: u64,
    events: Vec<JournalEvent>,
}

#[derive(Default)]
struct JournalState {
    ledgers: BTreeMap<LedgerId, LedgerState>,
    writes: u64,
}

/// Clone to keep a handle for reading `writes()` and `events()` after the adapter is moved.
#[derive(Clone, Default)]
pub struct MemoryJournalStore {
    inner: Arc<Mutex<JournalState>>,
}

impl MemoryJournalStore {
    /// Number of successful write calls so far.
    pub fn writes(&self) -> u64 {
        lock(&self.inner).map(|s| s.writes).unwrap_or(0)
    }
    /// The outbox of one ledger, in the order it was stored.
    pub fn events(&self, id: &LedgerId) -> Vec<JournalEvent> {
        lock(&self.inner)
            .map(|s| {
                s.ledgers
                    .get(id)
                    .map(|l| l.events.clone())
                    .unwrap_or_default()
            })
            .unwrap_or_default()
    }
}

impl JournalStore for MemoryJournalStore {
    async fn create_ledger(&self, id: &LedgerId) -> Result<(), AppError> {
        let mut s = lock(&self.inner)?;
        if s.ledgers.contains_key(id) {
            return Err(AppError::Store("ledger already exists".to_string()));
        }
        s.ledgers.insert(id.clone(), LedgerState::default());
        s.writes = s.writes.saturating_add(1);
        Ok(())
    }

    async fn load_tip(&self, id: &LedgerId) -> Result<LedgerTip, AppError> {
        let s = lock(&self.inner)?;
        let l = s.ledgers.get(id).ok_or(AppError::UnknownLedger)?;
        let latest = l.revisions.iter().map(|r| {
            let key = (r.table.clone(), r.document_id.clone());
            (key, (r.version, r.deleted))
        });
        Ok(LedgerTip::restore(
            id.clone(),
            l.tables.clone(),
            l.revisions.iter().map(|r| r.leaf_hash),
            latest,
            l.next_height,
        ))
    }

    async fn create_table(
        &self,
        id: &LedgerId,
        table: &TableName,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        let mut s = lock(&self.inner)?;
        let l = s.ledgers.get_mut(id).ok_or(AppError::UnknownLedger)?;
        if !l.tables.insert(table.clone()) {
            return Err(AppError::Store("table already stored".to_string()));
        }
        l.events.extend_from_slice(events);
        s.writes = s.writes.saturating_add(1);
        Ok(())
    }

    async fn append_block(
        &self,
        id: &LedgerId,
        block: &CommittedBlock,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        let mut s = lock(&self.inner)?;
        let l = s.ledgers.get_mut(id).ok_or(AppError::UnknownLedger)?;
        let stored = u64::try_from(l.revisions.len()).unwrap_or(u64::MAX);
        if block.first_seq.0 != stored || block.height.0 != l.next_height {
            return Err(AppError::Journal(JournalError::VersionConflict));
        }
        l.revisions.extend(block.revisions.iter().cloned());
        l.next_height = block.height.0.saturating_add(1);
        l.events.extend_from_slice(events);
        s.writes = s.writes.saturating_add(1);
        Ok(())
    }

    async fn revisions(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        let s = lock(&self.inner)?;
        let l = s.ledgers.get(id).ok_or(AppError::UnknownLedger)?;
        Ok(l.revisions
            .iter()
            .filter(|r| range.contains(&r.seq.0))
            .cloned()
            .collect())
    }
    async fn leaf_hashes(&self, id: &LedgerId, range: Range<u64>) -> Result<Vec<Hash>, AppError> {
        let s = lock(&self.inner)?;
        let l = s.ledgers.get(id).ok_or(AppError::UnknownLedger)?;
        Ok(l.revisions
            .iter()
            .filter(|r| range.contains(&r.seq.0))
            .map(|r| r.leaf_hash)
            .collect())
    }
    /// The memory store holds typed records, so nothing is ever undecodable.
    async fn revisions_lenient(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError> {
        Ok((self.revisions(id, range).await?, Vec::new()))
    }

    async fn document_revisions(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &DocumentId,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        let s = lock(&self.inner)?;
        let l = s.ledgers.get(ledger).ok_or(AppError::UnknownLedger)?;
        Ok(l.revisions
            .iter()
            .filter(|r| &r.table == table && &r.document_id == doc)
            .cloned()
            .collect())
    }

    async fn latest_revision(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &DocumentId,
    ) -> Result<Option<RevisionRecord>, AppError> {
        let s = lock(&self.inner)?;
        let l = s.ledgers.get(ledger).ok_or(AppError::UnknownLedger)?;
        Ok(l.revisions
            .iter()
            .rfind(|r| &r.table == table && &r.document_id == doc)
            .cloned())
    }
}
