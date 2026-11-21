//! What one worker tick did.
use super::fault::UpgradeFault;
use crate::domain::events::AnchorEvent;
use kyrbeis_ledger::domain::journal::DigestId;
use std::fmt;

/// Events produced by the tick and the per-anchor errors it met. The caller
/// logs the report; the worker has no logging port.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TickReport {
    pub events: Vec<AnchorEvent>,
    pub errors: Vec<UpgradeFault>,
    /// One entry per anchor whose attempt failed or was skipped this tick.
    pub failures: Vec<AttemptFailure>,
}

/// Which anchor failed, at which step, and the fixed error kind. Never holds
/// URLs, receipt bytes or proof bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttemptFailure {
    pub digest_id: DigestId,
    pub step: String,
    pub kind: String,
}

impl fmt::Display for AttemptFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "anchor attempt failed: digest={} step={} error={}",
            self.digest_id.as_str(),
            self.step,
            self.kind
        )
    }
}

impl TickReport {
    pub(super) fn fail(&mut self, digest_id: &DigestId, step: &str, kind: &str) {
        self.failures.push(AttemptFailure {
            digest_id: digest_id.clone(),
            step: step.to_string(),
            kind: kind.to_string(),
        });
    }

    /// One line for the logs: anchors submitted, confirmed and failed this tick.
    pub fn summary(&self) -> String {
        // One pass over the events, counting both kinds at once.
        let (submitted, confirmed) = self.events.iter().fold((0, 0), |(s, c), e| match e {
            AnchorEvent::AnchorPending { .. } => (s + 1, c),
            AnchorEvent::AnchorConfirmed { .. } => (s, c + 1),
            _ => (s, c),
        });
        format!(
            "anchor pass: submitted {submitted}, confirmed {confirmed}, failed {}",
            self.failures.len()
        )
    }
}
