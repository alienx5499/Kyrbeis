//! Keep headers that are deep enough never to change. Adapter part.
//!
//! A header is kept only once the block `CONFIRMATIONS - 1` above it is also
//! served, so a reorg near the tip can never leave a stale header here.
//! Misses, absent blocks and errors are always asked again.

use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_anchoring::domain::state::BlockHeader;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Confirmations a header needs before it is kept.
pub const CONFIRMATIONS: u64 = 6;

/// Wraps a header port with a bounded in-memory map by height.
pub struct CachedHeaders<H> {
    inner: H,
    capacity: usize,
    kept: Mutex<BTreeMap<u64, BlockHeader>>,
}

impl<H> CachedHeaders<H> {
    pub fn new(inner: H, capacity: usize) -> Self {
        Self {
            inner,
            capacity,
            kept: Mutex::new(BTreeMap::new()),
        }
    }

    fn get(&self, height: u64) -> Option<BlockHeader> {
        self.kept.lock().ok()?.get(&height).copied()
    }

    /// When full, the lowest height is dropped.
    fn keep(&self, height: u64, header: BlockHeader) {
        let Ok(mut kept) = self.kept.lock() else {
            return;
        };
        if kept.len() >= self.capacity {
            kept.pop_first();
        }
        if self.capacity > 0 {
            kept.insert(height, header);
        }
    }
}

impl<H: BitcoinHeaders> BitcoinHeaders for CachedHeaders<H> {
    async fn header(&self, height: u64) -> Result<Option<BlockHeader>, AnchoringError> {
        if let Some(h) = self.get(height) {
            return Ok(Some(h));
        }
        let Some(found) = self.inner.header(height).await? else {
            return Ok(None);
        };
        if let Some(probe) = height.checked_add(CONFIRMATIONS - 1)
            && matches!(self.inner.header(probe).await, Ok(Some(_)))
        {
            self.keep(height, found);
        }
        Ok(Some(found))
    }
}
