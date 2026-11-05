//! Worker settings.
use crate::domain::state::RetryBudget;

/// Minimum seconds between two submissions for one ledger (ANC-7.1).
pub const SUBMISSION_GAP_SECS: u64 = 3600;

/// What the caller decides: the retry budget and how many works one poll takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkerConfig {
    pub budget: RetryBudget,
    pub poll_limit: u32,
}
