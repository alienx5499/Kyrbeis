//! One validated line of the local hook journal. No IO, no wire format.
use super::{AgentAction, Hash64, PathField, Status, UtcSeconds};

/// A hook journal line whose fields have all been validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    tool: String,
    path: PathField,
    args_hash: Hash64,
    result_hash: Hash64,
    at: UtcSeconds,
}

impl Line {
    /// Build a line from validated parts.
    pub fn new(
        tool: String,
        path: PathField,
        args_hash: Hash64,
        result_hash: Hash64,
        at: UtcSeconds,
    ) -> Line {
        Line {
            tool,
            path,
            args_hash,
            result_hash,
            at,
        }
    }

    /// The path as the journal line wrote it.
    pub fn path(&self) -> &PathField {
        &self.path
    }

    /// The same line with its path replaced (used after the path is re-checked).
    pub fn with_path(mut self, path: PathField) -> Line {
        self.path = path;
        self
    }

    /// The action this line records; status is always `recorded`.
    pub fn into_action(self) -> AgentAction {
        AgentAction {
            tool: self.tool,
            path: self.path,
            args_hash: self.args_hash,
            result_hash: self.result_hash,
            status: Status::Recorded,
            at: self.at,
        }
    }
}
