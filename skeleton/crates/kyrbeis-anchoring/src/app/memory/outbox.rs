//! In-memory `AnchorOutbox`.
use super::lock;
use crate::app::error::AnchoringError;
use crate::app::ports::{AnchorOutbox, DigestWork};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId};
use std::sync::{Arc, Mutex};

#[derive(Debug, Default)]
struct Inner {
    next_id: i64,
    entries: Vec<(DigestWork, bool)>,
}

/// Work queue with increasing ids; `ack` marks an entry, it never removes it.
#[derive(Debug, Clone, Default)]
pub struct MemoryAnchorOutbox(Arc<Mutex<Inner>>);

impl MemoryAnchorOutbox {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds work and returns its outbox id.
    pub fn push(&self, ledger: &LedgerId, digest_id: &DigestId, digest: &Digest) -> i64 {
        let mut inner = self.0.lock().expect("outbox lock");
        inner.next_id += 1;
        let work = DigestWork {
            outbox_id: inner.next_id,
            ledger: ledger.clone(),
            digest_id: digest_id.clone(),
            digest: digest.clone(),
        };
        let id = work.outbox_id;
        inner.entries.push((work, false));
        id
    }

    /// Whether the entry exists and is acknowledged.
    pub fn is_acked(&self, outbox_id: i64) -> bool {
        let inner = self.0.lock().expect("outbox lock");
        inner
            .entries
            .iter()
            .any(|(w, acked)| w.outbox_id == outbox_id && *acked)
    }
}

impl AnchorOutbox for MemoryAnchorOutbox {
    async fn poll(&self, limit: u32) -> Result<Vec<DigestWork>, AnchoringError> {
        let inner = lock(&self.0)?;
        Ok(inner
            .entries
            .iter()
            .filter(|(_, acked)| !acked)
            .take(limit as usize)
            .map(|(w, _)| w.clone())
            .collect())
    }

    async fn ack(&self, outbox_id: i64) -> Result<(), AnchoringError> {
        let mut inner = lock(&self.0)?;
        for (w, acked) in inner.entries.iter_mut() {
            if w.outbox_id == outbox_id {
                *acked = true;
            }
        }
        Ok(())
    }
}
