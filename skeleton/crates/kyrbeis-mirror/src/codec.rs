//! Line JSON codec. Pure: no IO, no async.
//!
//! One line is `{"ledger":..,"digest_id":..,"tree_size":N,"root":"<64 hex>","issued_at":".."}`
//! in that field order. Proof bytes are never part of a line.

use crate::error::MirrorError;
use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_ledger::Hash;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    ledger: String,
    digest_id: String,
    tree_size: u64,
    root: String,
    issued_at: String,
}

const HEX: &[u8; 16] = b"0123456789abcdef";

fn to_hex(h: &Hash) -> String {
    let mut s = String::with_capacity(64);
    for b in h {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 15) as usize] as char);
    }
    s
}

fn nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}

fn from_hex(s: &str) -> Result<Hash, MirrorError> {
    let b = s.as_bytes();
    if b.len() != 64 {
        return Err(MirrorError::BadHash);
    }
    let mut out = [0u8; 32];
    for (i, pair) in b.chunks(2).enumerate() {
        let hi = nibble(pair[0]).ok_or(MirrorError::BadHash)?;
        let lo = nibble(pair[1]).ok_or(MirrorError::BadHash)?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

/// Encodes one entry as a single JSON line without a newline and without `ots`.
pub fn encode_line(e: &MirrorEntry) -> String {
    let line = Line {
        ledger: e.ledger.as_str().to_string(),
        digest_id: e.digest_id.as_str().to_string(),
        tree_size: e.tree_size,
        root: to_hex(&e.root),
        issued_at: e.issued_at.clone(),
    };
    serde_json::to_string(&line).expect("plain strings and integers always serialize")
}

/// Decodes one line. `ots` is always `None`.
pub fn decode_line(s: &str) -> Result<MirrorEntry, MirrorError> {
    let line: Line = serde_json::from_str(s).map_err(|_| MirrorError::BadLine)?;
    Ok(MirrorEntry {
        ledger: LedgerId::new(line.ledger),
        digest_id: DigestId::new(line.digest_id),
        tree_size: line.tree_size,
        root: from_hex(&line.root)?,
        issued_at: line.issued_at,
        ots: None,
    })
}

/// Parses a line file. Blank lines are skipped; `tree_size` must strictly increase.
pub fn parse_file(text: &str) -> Result<Vec<MirrorEntry>, MirrorError> {
    let mut out: Vec<MirrorEntry> = Vec::new();
    for l in text.lines().filter(|l| !l.is_empty()) {
        let e = decode_line(l)?;
        if out.last().is_some_and(|p| e.tree_size <= p.tree_size) {
            return Err(MirrorError::BadLine);
        }
        out.push(e);
    }
    Ok(out)
}
