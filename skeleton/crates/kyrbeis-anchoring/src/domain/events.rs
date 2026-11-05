//! Events a successful anchor command produces.
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnchorEvent {
    AnchorRequested {
        digest_id: DigestId,
        ledger: LedgerId,
    },
    AnchorPending {
        digest_id: DigestId,
    },
    AnchorConfirmed {
        digest_id: DigestId,
        bitcoin_height: u64,
    },
    AnchorFailed {
        digest_id: DigestId,
        reason: String,
    },
}
