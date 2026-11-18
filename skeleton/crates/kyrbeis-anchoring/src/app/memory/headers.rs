//! In-memory `BitcoinHeaders`.
use super::lock;
use crate::app::error::AnchoringError;
use crate::app::ports::BitcoinHeaders;
use crate::domain::state::BlockHeader;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Headers set by the test; every other height is absent.
#[derive(Debug, Clone, Default)]
pub struct MemoryHeaders(Arc<Mutex<BTreeMap<u64, BlockHeader>>>);

impl MemoryHeaders {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&self, height: u64, header: BlockHeader) {
        self.0.lock().expect("headers lock").insert(height, header);
    }
}

impl BitcoinHeaders for MemoryHeaders {
    async fn header(&self, height: u64) -> Result<Option<BlockHeader>, AnchoringError> {
        Ok(lock(&self.0)?.get(&height).copied())
    }
}
