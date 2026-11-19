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
    /// A digest at this tree size is already stored for the ledger.
    DigestExists,
    Store(String),
    /// The two header sources disagree.
    HeaderDisagreement,
    /// A header could not be obtained or accepted, for any other reason.
    HeaderUnavailable,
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
            AppError::DigestExists => f.write_str("digest already exists"),
            AppError::Store(m) => write!(f, "store: {m}"),
            AppError::HeaderDisagreement => f.write_str("header sources disagree"),
            AppError::HeaderUnavailable => f.write_str("header unavailable"),
        }
    }
}

impl std::error::Error for AppError {}
