//! Per-anchor faults a tick reports without aborting.
use super::error::AnchoringError;
use crate::domain::error::AnchorError;
use std::fmt;

/// Why one anchor's upgrade or submission did not go through this tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpgradeFault {
    /// The proof bytes do not parse.
    Parse,
    /// The proof parses but does not stamp the anchor's root.
    Verify,
    /// The domain refused.
    Domain(AnchorError),
    /// A calendar call failed.
    Calendar,
    /// A store call failed for this anchor (conflict, get, reload).
    Store(AnchoringError),
}

impl fmt::Display for UpgradeFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse => f.write_str("proof does not parse"),
            Self::Verify => f.write_str("proof does not verify"),
            Self::Domain(e) => e.fmt(f),
            Self::Calendar => f.write_str("calendar failed"),
            Self::Store(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for UpgradeFault {}
