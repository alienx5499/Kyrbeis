//! Lowercase hex for 32-byte hashes (PGJ-14.2). Small enough to avoid a dependency.
use kyrbeis_ledger::Hash;

const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// 64 lowercase hex characters.
pub fn encode_hash(hash: &Hash) -> String {
    let mut out = String::with_capacity(64);
    for b in hash {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 15) as usize] as char);
    }
    out
}

/// Accepts exactly 64 lowercase hex characters.
pub fn decode_hash(text: &str) -> Option<Hash> {
    let bytes = text.as_bytes();
    if bytes.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, pair) in bytes.chunks(2).enumerate() {
        out[i] = (nibble(pair[0])? << 4) | nibble(pair[1])?;
    }
    Some(out)
}

fn nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}
