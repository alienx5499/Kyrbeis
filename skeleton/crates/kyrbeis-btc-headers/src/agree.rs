//! Combine two source outcomes (HDR-5). Pure part.

use crate::error::HeaderError;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::AppError;

/// Both sources must succeed and say the same thing; never pick one silently.
pub fn agree(
    a: Result<Option<BlockHeader>, AppError>,
    b: Result<Option<BlockHeader>, AppError>,
) -> Result<Option<BlockHeader>, HeaderError> {
    match (a, b) {
        (Err(_), _) | (_, Err(_)) => Err(HeaderError::SourceFailed),
        (Ok(None), Ok(None)) => Ok(None),
        (Ok(Some(x)), Ok(Some(y))) if x == y => Ok(Some(x)),
        _ => Err(HeaderError::Disagreement),
    }
}
