//! Errors of the application layer. No token, URL or document body is carried.
use std::fmt;

use super::port::PortError;
use crate::domain::error::DomainError;

/// Why a command or query failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    /// A value was rejected; nothing was written.
    Domain(DomainError),
    /// A ledger call failed, including a version conflict.
    Port(PortError),
    /// The number is already used under the GSTIN and Financial_Year.
    DuplicateNumber,
    /// The year's index holds the maximum number of entries; nothing was written.
    IndexFull,
    /// The requested document does not exist.
    NotFound,
    /// No digest covers the newest revision and none may be issued.
    NoCoveringDigest,
    /// A stored document does not have the shape this app writes.
    MalformedDocument,
}

impl From<DomainError> for AppError {
    fn from(e: DomainError) -> Self {
        match e {
            DomainError::IndexFull => Self::IndexFull,
            other => Self::Domain(other),
        }
    }
}

impl From<PortError> for AppError {
    fn from(e: PortError) -> Self {
        Self::Port(e)
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(e) => write!(f, "{e}"),
            Self::Port(PortError::Unreachable) => f.write_str("the ledger could not be reached"),
            Self::Port(PortError::Conflict) => {
                f.write_str("the document changed meanwhile; try again")
            }
            Self::Port(PortError::Rejected(code)) => {
                write!(f, "the ledger rejected the request: {code}")
            }
            Self::DuplicateNumber => {
                f.write_str("this invoice number is already used for the year")
            }
            Self::IndexFull => f.write_str("the year's index is full"),
            Self::NotFound => f.write_str("not found"),
            Self::NoCoveringDigest => f.write_str("no digest covers this invoice yet"),
            Self::MalformedDocument => f.write_str("a stored document could not be read"),
        }
    }
}

impl std::error::Error for AppError {}
