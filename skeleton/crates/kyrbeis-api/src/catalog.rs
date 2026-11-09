//! `Catalog` port (design D2): which ledgers exist. No ledger-listing port
//! exists elsewhere, and the loops need "each ledger".
#![allow(async_fn_in_trait)]
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

pub trait Catalog {
    /// Every ledger id, in ascending order.
    async fn ledger_ids(&self) -> Result<Vec<LedgerId>, AppError>;
    /// Called after a ledger is created. Adapters that read the ledgers from
    /// the database itself keep the default.
    fn note_created(&self, _id: &LedgerId) {}
}

/// Registry filled by `create_ledger`, for tests and local runs.
#[derive(Debug, Clone, Default)]
pub struct MemoryCatalog(Arc<Mutex<BTreeSet<LedgerId>>>);

impl MemoryCatalog {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Catalog for MemoryCatalog {
    async fn ledger_ids(&self) -> Result<Vec<LedgerId>, AppError> {
        let set = self
            .0
            .lock()
            .map_err(|_| AppError::Store("lock poisoned".to_string()))?;
        Ok(set.iter().cloned().collect())
    }

    fn note_created(&self, id: &LedgerId) {
        if let Ok(mut set) = self.0.lock() {
            set.insert(id.clone());
        }
    }
}
