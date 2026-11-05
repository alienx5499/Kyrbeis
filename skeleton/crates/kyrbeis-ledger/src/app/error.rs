// AppError: every reason an application step is refused.
use crate::domain::journal::JournalError;
use std::fmt;

/// Why a command or query failed. Carries no document data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    Journal(JournalError),
    UnknownLedger,
    UnknownDigest,
    ProofOutOfRange,
    Store(String),
}

impl From<JournalError> for AppError {
    fn from(e: JournalError) -> Self {
        AppError::Journal(e)
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Journal(e) => write!(f, "journal: {e}"),
            AppError::UnknownLedger => f.write_str("unknown ledger"),
            AppError::UnknownDigest => f.write_str("unknown digest"),
            AppError::ProofOutOfRange => f.write_str("proof request out of range"),
            AppError::Store(m) => write!(f, "store: {m}"),
        }
    }
}

impl std::error::Error for AppError {}
