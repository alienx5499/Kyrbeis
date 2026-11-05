//! The anchor aggregate: one digest's Bitcoin timestamp and its progress.
use super::state::AnchorState;
use kyrbeis_ledger::Hash;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};

/// A digest root on its way to a Bitcoin confirmation.
///
/// `root` never changes after creation. `version` starts at zero and grows by
/// one on every successful command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anchor {
    pub digest_id: DigestId,
    pub ledger: LedgerId,
    pub root: Hash,
    pub state: AnchorState,
    pub version: u64,
    pub attempts: u32,
    /// Epoch seconds.
    pub requested_at: u64,
    /// Epoch seconds of the accepted submission.
    pub submitted_at: Option<u64>,
    pub last_error: Option<String>,
}
