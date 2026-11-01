use sha2::{Digest, Sha256};

/// Compute leaf hash: SHA-256(0x00 || canonical_bytes).
pub fn leaf_hash(canonical_bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update([0x00]);
    hasher.update(canonical_bytes);
    hasher.finalize().into()
}

/// Compute node hash: SHA-256(0x01 || left || right).
pub fn node_hash(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update([0x01]);
    hasher.update(left);
    hasher.update(right);
    hasher.finalize().into()
}

/// Compute empty root: SHA-256(empty string).
pub fn empty_root() -> [u8; 32] {
    let hasher = Sha256::new();
    hasher.finalize().into()
}
