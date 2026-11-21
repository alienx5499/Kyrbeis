//! One public source of Bitcoin block headers. Adapter part.
#![allow(async_fn_in_trait)]

use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::AppError;

use crate::error::HeaderError;

/// A single header source. `Ok(None)` when it has no block at `h`.
pub trait HeaderSource {
    async fn header(&self, h: u64) -> Result<Option<BlockHeader>, AppError>;

    /// `header` with the failure kind kept, for logs. Sources that cannot
    /// tell report `SourceFailed`.
    async fn try_header(&self, h: u64) -> Result<Option<BlockHeader>, HeaderError> {
        self.header(h).await.map_err(|_| HeaderError::SourceFailed)
    }
}
