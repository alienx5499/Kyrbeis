//! Ask two sources in sequence and combine with `agree`. Adapter part.

use crate::agree::agree;
use crate::source::HeaderSource;
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::AppError;

/// Both sources are always asked, `a` first, then `b`.
pub struct DualSourceHeaders<A, B> {
    a: A,
    b: B,
}

impl<A, B> DualSourceHeaders<A, B> {
    pub fn new(a: A, b: B) -> Self {
        Self { a, b }
    }
}

impl<A: HeaderSource, B: HeaderSource> BitcoinHeaders for DualSourceHeaders<A, B> {
    async fn header(&self, height: u64) -> Result<Option<BlockHeader>, AnchoringError> {
        let ra = self.a.try_header(height).await;
        let rb = self.b.try_header(height).await;
        // A failed source is named, with its kind, so the worker can log it.
        for (source, r) in [("A", &ra), ("B", &rb)] {
            if let Err(e) = r {
                return Err(AnchoringError::HeaderSource {
                    source,
                    kind: e.to_string(),
                });
            }
        }
        agree(ra.map_err(AppError::from), rb.map_err(AppError::from))
            .map_err(|e| AnchoringError::from(AppError::from(e)))
    }
}
