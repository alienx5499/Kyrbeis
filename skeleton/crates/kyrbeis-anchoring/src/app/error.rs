//! Typed errors of the anchoring application. Ports return `AnchoringError`;
//! an anchor-store version conflict is its own variant, so callers never match
//! on the ledger's journal error to learn it.
use crate::domain::error::AnchorError;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::JournalError;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnchoringError {
    /// A domain command or codec refused.
    Anchor(AnchorError),
    /// An insert met an existing row, or an update met another version.
    StoreConflict,
    /// The two header sources disagree.
    HeaderDisagreement,
    /// A header could not be obtained or accepted, for any other reason.
    HeaderUnavailable,
    /// One named header source failed; `kind` is a fixed text or HTTP status.
    HeaderSource { source: &'static str, kind: String },
    /// An adapter fault whose free text comes from outside, as `AppError::Store`.
    Port(String),
}

impl From<AnchorError> for AnchoringError {
    fn from(e: AnchorError) -> Self {
        Self::Anchor(e)
    }
}

impl From<AppError> for AnchoringError {
    fn from(e: AppError) -> Self {
        match e {
            AppError::Journal(JournalError::VersionConflict) => Self::StoreConflict,
            AppError::HeaderDisagreement => Self::HeaderDisagreement,
            AppError::HeaderUnavailable => Self::HeaderUnavailable,
            AppError::Store(m) => Self::Port(m),
            other => Self::Port(other.to_string()),
        }
    }
}

impl From<AnchoringError> for AppError {
    fn from(e: AnchoringError) -> Self {
        match e {
            AnchoringError::StoreConflict => AppError::Journal(JournalError::VersionConflict),
            AnchoringError::HeaderDisagreement => AppError::HeaderDisagreement,
            AnchoringError::HeaderUnavailable | AnchoringError::HeaderSource { .. } => {
                AppError::HeaderUnavailable
            }
            AnchoringError::Port(m) => AppError::Store(m),
            AnchoringError::Anchor(a) => AppError::Store(a.text().to_string()),
        }
    }
}

impl fmt::Display for AnchoringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Anchor(e) => e.fmt(f),
            Self::StoreConflict => f.write_str("anchor store: version conflict"),
            Self::HeaderDisagreement => f.write_str("header sources disagree"),
            Self::HeaderUnavailable => f.write_str("header unavailable"),
            Self::HeaderSource { source, kind } => write!(f, "header source {source}: {kind}"),
            Self::Port(m) => write!(f, "store: {m}"),
        }
    }
}

impl std::error::Error for AnchoringError {}
