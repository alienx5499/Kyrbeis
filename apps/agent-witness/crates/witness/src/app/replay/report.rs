//! Replay result types and their text form (W5.5, W5.6).
use std::fmt;

use crate::app::port::{PortError, SourceError};

/// What a replay did. `read == sent + present + invalid` on success.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReplayReport {
    pub read: usize,
    pub sent: usize,
    pub present: usize,
    pub invalid: usize,
}

impl ReplayReport {
    pub fn render(&self) -> String {
        format!(
            "Lines read: {}\nSent: {}\nAlready present: {}\nInvalid: {}\n",
            self.read, self.sent, self.present, self.invalid
        )
    }
}

/// Why a replay stopped early.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayCause {
    Source(SourceError),
    Port(PortError),
    /// The session just committed could not be read back; names the session id.
    SessionMissing(String),
}

impl From<PortError> for ReplayCause {
    fn from(e: PortError) -> Self {
        ReplayCause::Port(e)
    }
}

impl fmt::Display for ReplayCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayCause::Source(e) => e.fmt(f),
            ReplayCause::Port(e) => e.fmt(f),
            ReplayCause::SessionMissing(id) => {
                write!(f, "session {id} not found after it was committed")
            }
        }
    }
}

/// A failed replay with the partial report of what was done before it stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayFailure {
    pub cause: ReplayCause,
    pub report: ReplayReport,
}

impl ReplayFailure {
    pub fn render(&self) -> String {
        format!("replay failed: {}\n{}", self.cause, self.report.render())
    }
}

/// 0 on success, 1 on failure.
pub fn exit_code(r: &Result<ReplayReport, ReplayFailure>) -> i32 {
    if r.is_ok() { 0 } else { 1 }
}
