//! Domain values to JSON. Hashes are lowercase hex.
pub mod anchor;
pub mod digest;
pub mod head;
pub mod proof;
pub mod report;
pub mod revision;

/// Lowercase hex of `bytes`.
pub fn hex(bytes: &[u8]) -> String {
    hex::encode(bytes)
}
