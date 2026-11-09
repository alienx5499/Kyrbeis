//! Digests.
use super::hex;
use kyrbeis_ledger::domain::journal::{Digest, DigestId};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct DigestJson {
    pub id: String,
    pub tip_seq: u64,
    pub tree_size: u64,
    pub root: String,
    pub issued_at: String,
}

pub fn digest_json(id: &DigestId, d: &Digest) -> DigestJson {
    DigestJson {
        id: id.as_str().to_string(),
        tip_seq: d.tip_seq.0,
        tree_size: d.tree_size,
        root: hex(&d.root),
        issued_at: d.issued_at.clone(),
    }
}
