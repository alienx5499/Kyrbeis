//! What one worker tick did.
use crate::domain::events::AnchorEvent;

/// Events produced by the tick and the per-anchor errors it met. The caller
/// logs the report; the worker has no logging port.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TickReport {
    pub events: Vec<AnchorEvent>,
    pub errors: Vec<String>,
}
