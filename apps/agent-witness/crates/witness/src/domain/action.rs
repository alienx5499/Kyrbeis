//! One tool call of an agent: tool, path and hashes only, never raw content.
use super::{Hash64, PathField, UtcSeconds};

/// Status of a stored action. The only value is `recorded`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Recorded,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        "recorded"
    }
}

/// An agent action as stored in the ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentAction {
    pub tool: String,
    pub path: PathField,
    pub args_hash: Hash64,
    pub result_hash: Hash64,
    pub status: Status,
    pub at: UtcSeconds,
}
