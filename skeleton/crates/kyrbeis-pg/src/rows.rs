//! Pure row to domain mapping and checked integer conversion (PGJ-16.1, PGJ-16.2).
use kyrbeis_ledger::domain::journal::{
    DocumentId, RevisionRecord, RevisionSeq, TableName, Version,
};
use kyrbeis_ledger::{AppError, Hash};

fn bad_row() -> AppError {
    AppError::Store("bad stored row".into())
}

/// bigint to `u64`; a negative stored value is a bad row.
pub fn u64_from_db(v: i64) -> Result<u64, AppError> {
    u64::try_from(v).map_err(|_| bad_row())
}

/// `u64` to bigint for binding; overflow is refused.
pub fn i64_to_db(v: u64) -> Result<i64, AppError> {
    i64::try_from(v).map_err(|_| AppError::Store("value out of range".into()))
}

/// bytea to `Hash`; any length other than 32 is a bad row.
pub fn hash_from_db(bytes: &[u8]) -> Result<Hash, AppError> {
    bytes.try_into().map_err(|_| bad_row())
}

pub fn table_from_db(name: &str) -> Result<TableName, AppError> {
    TableName::new(name).map_err(|_| bad_row())
}

pub fn document_from_db(id: &str) -> Result<DocumentId, AppError> {
    DocumentId::new(id).map_err(|_| bad_row())
}

/// One `revisions` row as read from Postgres.
pub struct RevisionRow {
    pub seq: i64,
    pub table_name: String,
    pub document_id: String,
    pub version: i64,
    pub deleted: bool,
    pub canonical_bytes: Vec<u8>,
    pub leaf_hash: Vec<u8>,
}

impl RevisionRow {
    pub fn into_record(self) -> Result<RevisionRecord, AppError> {
        Ok(RevisionRecord {
            seq: RevisionSeq(u64_from_db(self.seq)?),
            table: table_from_db(&self.table_name)?,
            document_id: document_from_db(&self.document_id)?,
            version: Version(u64_from_db(self.version)?),
            canonical_bytes: self.canonical_bytes,
            leaf_hash: hash_from_db(&self.leaf_hash)?,
            deleted: self.deleted,
        })
    }
}
