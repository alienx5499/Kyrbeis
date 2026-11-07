//! One public source of Bitcoin block headers. Adapter part.
#![allow(async_fn_in_trait)]

use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::AppError;

/// A single header source. `Ok(None)` when it has no block at `h`.
pub trait HeaderSource {
    async fn header(&self, h: u64) -> Result<Option<BlockHeader>, AppError>;
}
