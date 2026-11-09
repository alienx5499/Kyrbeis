//! Revisions (API-2.5): `superseded` means "not the last of the history".
use super::hex;
use kyrbeis_ledger::domain::journal::RevisionRecord;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct RevisionJson {
    pub seq: u64,
    pub table: String,
    pub document_id: String,
    pub version: u64,
    pub deleted: bool,
    pub superseded: bool,
    pub leaf_hash: String,
    /// The canonical preimage as JSON, or null if the stored bytes are not JSON.
    pub canonical: Value,
}

pub fn revision_json(r: &RevisionRecord, superseded: bool) -> RevisionJson {
    RevisionJson {
        seq: r.seq.0,
        table: r.table.as_str().to_string(),
        document_id: r.document_id.as_str().to_string(),
        version: r.version.0,
        deleted: r.deleted,
        superseded,
        leaf_hash: hex(&r.leaf_hash),
        canonical: serde_json::from_slice(&r.canonical_bytes).unwrap_or(Value::Null),
    }
}

/// Every revision in order; all but the last are superseded.
pub fn history_json(rows: &[RevisionRecord]) -> Vec<RevisionJson> {
    let last = rows.len().saturating_sub(1);
    rows.iter()
        .enumerate()
        .map(|(i, r)| revision_json(r, i < last))
        .collect()
}
