//! Identities of Lines, actions and sessions (requirements W5.2, W6.4).
//!
//! The Line id is the Witness-side identity. Ledger document ids are UUIDs
//! derived from the first 16 bytes of a SHA-256 digest.

use sha2::{Digest, Sha256};

/// Constant document id of the Index_Document.
pub const INDEX_UUID: &str = "00000000-0000-0000-0000-000000000001";

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 0x0f) as usize] as char);
    }
    out
}

/// Lowercase hyphenated 8-4-4-4-12 text of the first 16 bytes of `digest`.
fn uuid_text(digest: &[u8; 32]) -> String {
    let h = hex(&digest[..16]);
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

/// Lowercase hex SHA-256 of the Line's exact bytes (no trailing newline).
pub fn line_id(line: &[u8]) -> String {
    hex(&sha256(line))
}

/// Action document id: UUID from the first 16 bytes of SHA-256 of the Line bytes.
pub fn action_uuid(line: &[u8]) -> String {
    uuid_text(&sha256(line))
}

/// Session document id: UUID from the first 16 bytes of
/// SHA-256("session\n" + line id of the first new Line).
pub fn session_uuid(first_line_id: &str) -> String {
    let mut input = Vec::with_capacity(8 + first_line_id.len());
    input.extend_from_slice(b"session\n");
    input.extend_from_slice(first_line_id.as_bytes());
    uuid_text(&sha256(&input))
}
