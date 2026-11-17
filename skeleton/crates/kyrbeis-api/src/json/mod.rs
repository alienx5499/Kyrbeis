//! Domain values to JSON. Hashes are lowercase hex.
pub mod anchor;
pub mod digest;
pub mod head;
pub mod proof;
pub mod report;
pub mod revision;

/// Lowercase hex of `bytes`.
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}
