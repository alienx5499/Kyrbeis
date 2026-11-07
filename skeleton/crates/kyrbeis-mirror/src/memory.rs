//! In-memory mirror. Each ledger has its own entries, ascending by `tree_size`.
//! The lock is a std mutex and no `.await` happens while it is held.

use crate::decide::{Plan, decide};
use crate::error::MirrorError;
use crate::ledger_name::check_file_ledger;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Mirror that keeps entries in memory, for tests and local runs.
#[derive(Debug, Default)]
pub struct MemoryMirror {
    ledgers: Mutex<BTreeMap<String, Vec<MirrorEntry>>>,
}

impl MemoryMirror {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Mirror for MemoryMirror {
    async fn publish(&self, entry: &MirrorEntry) -> Result<(), AppError> {
        let name = check_file_ledger(&entry.ledger)?;
        let mut all = self.ledgers.lock().map_err(|_| MirrorError::Io)?;
        let list = all.entry(name.to_string()).or_default();
        let plan = {
            let same = list.iter().find(|e| e.tree_size == entry.tree_size);
            decide(list.last(), same, entry)?
        };
        match plan {
            Plan::NoChange => {}
            Plan::Append => list.push(entry.clone()),
            Plan::AddProof => {
                if let Some(old) = list.iter_mut().find(|e| e.tree_size == entry.tree_size) {
                    old.ots = entry.ots.clone();
                }
            }
        }
        Ok(())
    }

    async fn entries(&self, ledger: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        let name = check_file_ledger(ledger)?;
        let all = self.ledgers.lock().map_err(|_| MirrorError::Io)?;
        Ok(all.get(name).cloned().unwrap_or_default())
    }
}
