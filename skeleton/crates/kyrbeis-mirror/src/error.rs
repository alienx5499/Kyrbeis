//! Mirror error type. Display text is fixed and never holds a value.

use kyrbeis_ledger::AppError;

/// Why a mirror operation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorError {
    NotAppend,
    Conflicting,
    BadLedgerName,
    BadLine,
    BadHash,
    Io,
    /// Names the environment variable only, never its value.
    Config(&'static str),
    Http,
    Oversize,
    Timeout,
}

impl From<MirrorError> for AppError {
    fn from(e: MirrorError) -> Self {
        let text = match e {
            MirrorError::NotAppend => "mirror entry is not an append".to_string(),
            MirrorError::Conflicting => "mirror entry conflicts with existing entry".to_string(),
            MirrorError::BadLedgerName => "mirror ledger name not allowed".to_string(),
            MirrorError::BadLine => "mirror line malformed".to_string(),
            MirrorError::BadHash => "mirror hash malformed".to_string(),
            MirrorError::Io => "mirror io failed".to_string(),
            MirrorError::Config(var) => format!("missing {var}"),
            MirrorError::Http => "mirror http failed".to_string(),
            MirrorError::Oversize => "mirror response too large".to_string(),
            MirrorError::Timeout => "mirror request timed out".to_string(),
        };
        AppError::Store(text)
    }
}
