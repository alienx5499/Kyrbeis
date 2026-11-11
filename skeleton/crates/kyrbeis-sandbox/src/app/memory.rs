// In-memory registry and clock, for tests and for wiring without Postgres.
use super::ports::{SandboxClock, SandboxRegistry};
use crate::domain::error::SandboxError;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_ledger::{Clock, MemoryClock};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Clone to keep a handle after the registry is moved.
#[derive(Clone, Default)]
pub struct MemorySandboxRegistry {
    rows: Arc<Mutex<Vec<(LedgerId, u64)>>>,
}

impl MemorySandboxRegistry {
    /// The recorded ledgers in record order.
    pub fn ids(&self) -> Vec<LedgerId> {
        self.rows
            .lock()
            .map(|r| r.iter().map(|(id, _)| id.clone()).collect())
            .unwrap_or_default()
    }
}

impl SandboxRegistry for MemorySandboxRegistry {
    async fn record(&self, l: &LedgerId, created_secs: u64) -> Result<(), SandboxError> {
        let mut rows = self.rows.lock().map_err(|_| SandboxError::Store)?;
        rows.push((l.clone(), created_secs));
        Ok(())
    }

    async fn expired(
        &self,
        created_before: u64,
        limit: u32,
    ) -> Result<Vec<LedgerId>, SandboxError> {
        let rows = self.rows.lock().map_err(|_| SandboxError::Store)?;
        let mut old: Vec<&(LedgerId, u64)> =
            rows.iter().filter(|(_, t)| *t < created_before).collect();
        old.sort_by_key(|(_, t)| *t);
        let take = usize::try_from(limit).unwrap_or(usize::MAX);
        Ok(old
            .into_iter()
            .take(take)
            .map(|(id, _)| id.clone())
            .collect())
    }

    async fn delete(&self, l: &LedgerId) -> Result<(), SandboxError> {
        let mut rows = self.rows.lock().map_err(|_| SandboxError::Store)?;
        rows.retain(|(id, _)| id != l);
        Ok(())
    }
}

/// Settable seconds; the text clock is the ledger crate's `MemoryClock`.
#[derive(Clone, Default)]
pub struct MemorySandboxClock {
    secs: Arc<AtomicU64>,
    text: MemoryClock,
}

impl MemorySandboxClock {
    pub fn new(secs: u64) -> Self {
        let clock = Self::default();
        clock.set(secs);
        clock
    }
    pub fn set(&self, secs: u64) {
        self.secs.store(secs, Ordering::SeqCst);
    }
}

impl Clock for MemorySandboxClock {
    fn now(&self) -> String {
        self.text.now()
    }
}

impl SandboxClock for MemorySandboxClock {
    fn now_secs(&self) -> u64 {
        self.secs.load(Ordering::SeqCst)
    }
}
