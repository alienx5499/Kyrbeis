//! Fields and hashes of an 80-byte Bitcoin header. Pure part.

use kyrbeis_ledger::Hash;
use sha2::{Digest, Sha256};

/// Double SHA-256 of the header, reversed into explorer order.
pub fn block_hash(h: &[u8; 80]) -> Hash {
    let mut out: Hash = Sha256::digest(Sha256::digest(h)).into();
    out.reverse();
    out
}

/// Merkle root in raw header order, unreversed.
pub fn merkle_root(h: &[u8; 80]) -> Hash {
    let mut out = [0u8; 32];
    out.copy_from_slice(&h[36..68]);
    out
}

/// The compact target (`nBits`), little endian at bytes 72..76.
pub fn target_bits(h: &[u8; 80]) -> u32 {
    u32::from_le_bytes([h[72], h[73], h[74], h[75]])
}
