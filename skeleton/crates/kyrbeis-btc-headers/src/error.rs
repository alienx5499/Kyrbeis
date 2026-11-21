//! Typed errors of the headers crate. Pure part.

use kyrbeis_ledger::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderError {
    BadLength,
    HashMismatch,
    BadPow,
    Disagreement,
    SourceFailed,
    /// A non-200, non-404 answer, with its HTTP status code.
    Status(u16),
    BadText,
    BadHex,
    Timeout,
    Oversize,
    Transport,
}

impl HeaderError {
    /// Short fixed text: no URL, no body, no hex.
    pub fn text(self) -> &'static str {
        match self {
            Self::BadLength => "header bad length",
            Self::HashMismatch => "header hash mismatch",
            Self::BadPow => "header proof of work",
            Self::Disagreement => "header disagreement",
            Self::SourceFailed => "header source failed",
            Self::Status(_) => "header source status",
            Self::BadText => "header source bad text",
            Self::BadHex => "header source bad hex",
            Self::Timeout => "header source timeout",
            Self::Oversize => "header source oversize",
            Self::Transport => "header source transport",
        }
    }
}

/// The fixed text, plus the status code for `Status`.
impl std::fmt::Display for HeaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Status(code) => write!(f, "{} {code}", self.text()),
            other => f.write_str(other.text()),
        }
    }
}

impl From<HeaderError> for AppError {
    fn from(e: HeaderError) -> Self {
        match e {
            HeaderError::Disagreement => AppError::HeaderDisagreement,
            _ => AppError::HeaderUnavailable,
        }
    }
}
