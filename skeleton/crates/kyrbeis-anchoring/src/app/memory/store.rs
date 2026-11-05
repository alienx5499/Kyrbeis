//! In-memory `AnchorStore`.
use super::lock;
use crate::app::ports::AnchorStore;
use crate::domain::anchor::Anchor;
use crate::domain::state::AnchorState;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{DigestId, JournalError, LedgerId};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

const CONFLICT: AppError = AppError::Journal(JournalError::VersionConflict);

/// Anchors keyed by digest id.
#[derive(Debug, Clone, Default)]
pub struct MemoryAnchorStore(Arc<Mutex<BTreeMap<DigestId, Anchor>>>);

impl MemoryAnchorStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl AnchorStore for MemoryAnchorStore {
    async fn get(&self, id: &DigestId) -> Result<Option<Anchor>, AppError> {
        Ok(lock(&self.0)?.get(id).cloned())
    }

    async fn save(&self, a: &Anchor, expected_version: Option<u64>) -> Result<(), AppError> {
        let mut map = lock(&self.0)?;
        match (expected_version, map.get(&a.digest_id)) {
            (None, None) if a.version == 0 => {}
            (Some(v), Some(stored)) if stored.version == v => {}
            _ => return Err(CONFLICT),
        }
        map.insert(a.digest_id.clone(), a.clone());
        Ok(())
    }

    async fn list_pending(&self, limit: u32) -> Result<Vec<Anchor>, AppError> {
        let map = lock(&self.0)?;
        Ok(map
            .values()
            .filter(|a| matches!(a.state, AnchorState::Pending { .. }))
            .take(limit as usize)
            .cloned()
            .collect())
    }

    async fn last_submitted_at(&self, ledger: &LedgerId) -> Result<Option<u64>, AppError> {
        let map = lock(&self.0)?;
        Ok(map
            .values()
            .filter(|a| &a.ledger == ledger)
            .filter_map(|a| a.submitted_at)
            .max())
    }
}
