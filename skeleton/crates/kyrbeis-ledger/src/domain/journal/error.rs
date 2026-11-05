// JournalError: every reason a journal step is refused. Carries no document data.
use crate::domain::merkle::MerkleError;
use kyrbeis_hash::HashError;
use std::fmt;

/// Why a journal step was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalError {
    EmptyBlock,
    UnknownTable,
    TableExists,
    InvalidTableName,
    VersionConflict,
    WriteAfterDelete,
    DeleteMissing,
    DuplicateDocumentInBlock,
    EmptyLedger,
    Hash(HashError),
    Merkle(MerkleError),
}

impl fmt::Display for JournalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JournalError::EmptyBlock => f.write_str("a block must hold at least one write"),
            JournalError::UnknownTable => f.write_str("table was not created in this ledger"),
            JournalError::TableExists => f.write_str("table already exists in this ledger"),
            JournalError::InvalidTableName => {
                f.write_str("table name must be 1 to 63 characters of a-z, 0-9 or _")
            }
            JournalError::VersionConflict => f.write_str("expected version does not match"),
            JournalError::WriteAfterDelete => f.write_str("document is already deleted"),
            JournalError::DeleteMissing => f.write_str("document to delete does not exist"),
            JournalError::DuplicateDocumentInBlock => {
                f.write_str("a block may write each document only once")
            }
            JournalError::EmptyLedger => f.write_str("ledger has no revision yet"),
            JournalError::Hash(e) => write!(f, "hashing failed: {e}"),
            JournalError::Merkle(e) => write!(f, "merkle tree failed: {e}"),
        }
    }
}

impl std::error::Error for JournalError {}
