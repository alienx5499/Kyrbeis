//! Acceptance of one raw header against a named hash. Pure part.
//!
//! Order: length (HDR-3.1), hash compare (HDR-3.2), target (HDR-3.4),
//! hash <= target (HDR-3.3), then build the `BlockHeader` (HDR-3.6).

use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::Hash;

use crate::error::HeaderError;
use crate::header::{block_hash, merkle_root, target_bits};
use crate::pow::target;

/// Accept `bytes` as the header of the block named `named` (explorer order).
pub fn accept_header(bytes: &[u8], named: &Hash) -> Result<BlockHeader, HeaderError> {
    let h: &[u8; 80] = bytes.try_into().map_err(|_| HeaderError::BadLength)?;
    let computed = block_hash(h);
    if computed != *named {
        return Err(HeaderError::HashMismatch);
    }
    let t = target(target_bits(h))?;
    // Both are big-endian arrays of equal length, so slice order is numeric order.
    if computed[..] > t[..] {
        return Err(HeaderError::BadPow);
    }
    Ok(BlockHeader {
        merkle_root: merkle_root(h),
        block_hash: computed,
    })
}
