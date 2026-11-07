//! Strict lowercase hex. Pure part.

use crate::error::HeaderError;

fn nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

/// Decode lowercase hex of even length; anything else is `BadHex`.
pub fn decode(s: &str) -> Result<Vec<u8>, HeaderError> {
    let b = s.as_bytes();
    if !b.len().is_multiple_of(2) {
        return Err(HeaderError::BadHex);
    }
    b.chunks(2)
        .map(|p| match (nibble(p[0]), nibble(p[1])) {
            (Some(h), Some(l)) => Ok(h << 4 | l),
            _ => Err(HeaderError::BadHex),
        })
        .collect()
}

pub fn encode(bytes: &[u8]) -> String {
    const D: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &x in bytes {
        out.push(D[(x >> 4) as usize] as char);
        out.push(D[(x & 15) as usize] as char);
    }
    out
}
