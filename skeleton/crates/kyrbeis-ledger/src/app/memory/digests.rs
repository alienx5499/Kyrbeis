// In-memory DigestStore with a writes counter and an event outbox.
use super::support::lock;
use crate::app::error::AppError;
use crate::app::ports::DigestStore;
use crate::domain::journal::{Digest, DigestId, JournalEvent, LedgerId};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct DigestState {
    digests: BTreeMap<LedgerId, Vec<(DigestId, Digest)>>,
    events: Vec<JournalEvent>,
    writes: u64,
}

/// Clone to keep a handle for reading `writes()` and `events()` after the adapter is moved.
#[derive(Clone, Default)]
pub struct MemoryDigestStore {
    inner: Arc<Mutex<DigestState>>,
}

impl MemoryDigestStore {
    /// Number of successful write calls so far.
    pub fn writes(&self) -> u64 {
        lock(&self.inner).map(|s| s.writes).unwrap_or(0)
    }
    /// The outbox, in the order it was stored.
    pub fn events(&self) -> Vec<JournalEvent> {
        lock(&self.inner)
            .map(|s| s.events.clone())
            .unwrap_or_default()
    }
}

impl DigestStore for MemoryDigestStore {
    async fn save(
        &self,
        ledger: &LedgerId,
        id: &DigestId,
        digest: &Digest,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        let mut s = lock(&self.inner)?;
        let stored = s.digests.entry(ledger.clone()).or_default();
        if stored.iter().any(|(_, d)| d.tree_size == digest.tree_size) {
            return Err(AppError::DigestExists);
        }
        stored.push((id.clone(), digest.clone()));
        s.events.extend_from_slice(events);
        s.writes = s.writes.saturating_add(1);
        Ok(())
    }

    async fn list(&self, ledger: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError> {
        Ok(lock(&self.inner)?
            .digests
            .get(ledger)
            .cloned()
            .unwrap_or_default())
    }

    async fn get(&self, ledger: &LedgerId, id: &DigestId) -> Result<Option<Digest>, AppError> {
        let s = lock(&self.inner)?;
        Ok(s.digests
            .get(ledger)
            .and_then(|v| v.iter().find(|(d, _)| d == id))
            .map(|(_, digest)| digest.clone()))
    }
}
