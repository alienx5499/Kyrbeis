// Shared helpers and the counter-based clock and id generator.
use crate::app::error::AppError;
use crate::app::ports::{Clock, IdGenerator};
use crate::domain::journal::{DigestId, LedgerId};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// Locks a mutex; a poisoned lock becomes `Store`.
pub(in crate::app) fn lock<T>(m: &Mutex<T>) -> Result<MutexGuard<'_, T>, AppError> {
    m.lock()
        .map_err(|_| AppError::Store("lock poisoned".to_string()))
}

/// A clock that moves one second per call, from a fixed start.
#[derive(Debug, Clone, Default)]
pub struct MemoryClock(Arc<AtomicU64>);

impl Clock for MemoryClock {
    fn now(&self) -> String {
        let n = self.0.fetch_add(1, Ordering::SeqCst);
        format!(
            "2026-01-01T{:02}:{:02}:{:02}Z",
            (n / 3600) % 24,
            (n / 60) % 60,
            n % 60
        )
    }
}

/// Counter-based ids: `ledger-1`, `ledger-2`, ... and `digest-1`, ...
#[derive(Debug, Clone, Default)]
pub struct MemoryIds {
    ledgers: Arc<AtomicU64>,
    digests: Arc<AtomicU64>,
}

impl IdGenerator for MemoryIds {
    fn ledger_id(&self) -> LedgerId {
        LedgerId::new(format!(
            "ledger-{}",
            self.ledgers.fetch_add(1, Ordering::SeqCst) + 1
        ))
    }
    fn digest_id(&self) -> DigestId {
        DigestId::new(format!(
            "digest-{}",
            self.digests.fetch_add(1, Ordering::SeqCst) + 1
        ))
    }
}
