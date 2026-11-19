//! A clock the test moves by hand.
use crate::domain::time::rfc3339_from_epoch;
use kyrbeis_ledger::Clock;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Epoch seconds, shared between clones.
#[derive(Debug, Clone, Default)]
pub struct ManualClock(Arc<AtomicU64>);

impl ManualClock {
    pub fn new(epoch_secs: u64) -> Self {
        Self(Arc::new(AtomicU64::new(epoch_secs)))
    }

    pub fn set(&self, epoch_secs: u64) {
        self.0.store(epoch_secs, Ordering::SeqCst);
    }

    pub fn advance(&self, secs: u64) {
        self.0.fetch_add(secs, Ordering::SeqCst);
    }

    pub fn epoch(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

impl Clock for ManualClock {
    fn now(&self) -> String {
        rfc3339_from_epoch(self.epoch())
    }
}
