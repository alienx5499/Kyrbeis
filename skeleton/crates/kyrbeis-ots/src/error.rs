//! Typed errors for OTS parsing, verification and calendar access.
//!
//! Every variant has fixed text; no variant carries input bytes.
use std::fmt;

/// Everything that can go wrong in this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OtsError {
    /// The magic bytes at the start are wrong.
    BadHeader,
    /// The format version is not 1.
    BadVersion,
    /// The file digest type is not sha256.
    BadDigestType,
    /// An operation tag is not sha256, append or prepend.
    UnknownOp,
    /// An attestation tag is neither pending nor Bitcoin.
    UnknownAttestation,
    /// The input ends before the proof does.
    Truncated,
    /// Bytes remain after the proof.
    TrailingBytes,
    /// A variable-length integer is malformed or too large.
    BadVarint,
    /// The input is larger than the total size limit.
    TooLarge,
    /// The proof holds more nodes than the operation limit.
    TooManyOps,
    /// An argument is longer than the argument limit.
    ArgTooLong,
    /// The tree is deeper than the depth limit.
    TooDeep,
    /// A pending calendar URL is not valid text.
    BadUrl,
    /// The proof's file digest differs from the expected root.
    RootMismatch,
    /// A calendar answered with an error or nonsense.
    Calendar,
    /// A calendar did not answer in time.
    Timeout,
    /// A calendar answer is larger than the allowed size.
    Oversize,
}

impl OtsError {
    /// The fixed message for this error.
    pub const fn text(&self) -> &'static str {
        match self {
            Self::BadHeader => "ots: bad header",
            Self::BadVersion => "ots: unsupported version",
            Self::BadDigestType => "ots: unsupported file digest type",
            Self::UnknownOp => "ots: unknown operation",
            Self::UnknownAttestation => "ots: unknown attestation",
            Self::Truncated => "ots: input ends early",
            Self::TrailingBytes => "ots: trailing bytes after proof",
            Self::BadVarint => "ots: bad variable-length integer",
            Self::TooLarge => "ots: input too large",
            Self::TooManyOps => "ots: too many operations",
            Self::ArgTooLong => "ots: argument too long",
            Self::TooDeep => "ots: tree too deep",
            Self::BadUrl => "ots: bad calendar url",
            Self::RootMismatch => "ots: file digest differs from root",
            Self::Calendar => "ots: calendar error",
            Self::Timeout => "ots: calendar timed out",
            Self::Oversize => "ots: calendar answer too large",
        }
    }
}

impl fmt::Display for OtsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl std::error::Error for OtsError {}
