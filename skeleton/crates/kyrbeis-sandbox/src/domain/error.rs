// Sandbox failures. No detail is carried, so nothing sensitive can leak.
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxError {
    /// No sandbox database is configured.
    Disabled,
    /// A store or connection failed.
    Store,
    /// The tamper update did not change exactly one row.
    TamperMismatch,
}

impl fmt::Display for SandboxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SandboxError::Disabled => "sandbox is disabled",
            SandboxError::Store => "sandbox store failed",
            SandboxError::TamperMismatch => "tamper update did not change exactly one row",
        })
    }
}

impl std::error::Error for SandboxError {}
