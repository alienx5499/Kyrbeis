//! Typed errors of the anchoring domain. Every variant has fixed text and
//! carries no input data.
use std::fmt;

/// Everything a domain command or codec can refuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorError {
    /// The command does not apply to the anchor's current state.
    InvalidState,
    /// A command carried a root other than the anchor's root.
    RootMismatch,
    /// A submission carried no receipts.
    NoReceipts,
    /// No Bitcoin header confirms the proof.
    HeaderRefused,
    /// The retry budget is not used up yet.
    BudgetNotReached,
    /// The proof bytes do not parse or do not verify.
    BadProof,
    /// A timestamp is not in the form `YYYY-MM-DDTHH:MM:SSZ`.
    BadTime,
    /// Stored receipt bytes are truncated, have trailing bytes or bad text.
    BadReceipts,
    /// A receipt count or field is longer than `u32::MAX` bytes.
    FieldTooLong,
}

impl AnchorError {
    /// The fixed message for this error.
    pub const fn text(&self) -> &'static str {
        match self {
            Self::InvalidState => "anchor: command not allowed in this state",
            Self::RootMismatch => "anchor: root differs from the anchor's root",
            Self::NoReceipts => "anchor: submission has no receipts",
            Self::HeaderRefused => "anchor: no bitcoin header confirms the proof",
            Self::BudgetNotReached => "anchor: retry budget not used up",
            Self::BadProof => "anchor: proof does not parse or verify",
            Self::BadTime => "anchor: time is not YYYY-MM-DDTHH:MM:SSZ",
            Self::BadReceipts => "anchor: stored receipts are malformed",
            Self::FieldTooLong => "anchor: receipt field is too long to store",
        }
    }
}

impl fmt::Display for AnchorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl std::error::Error for AnchorError {}
