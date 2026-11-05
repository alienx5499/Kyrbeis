//! The `record_submission` command: a calendar accepted the anchor's root.
use super::anchor::Anchor;
use super::error::AnchorError;
use super::events::AnchorEvent;
use super::state::AnchorState;
use kyrbeis_ledger::Hash;
use kyrbeis_ots::proof::Receipt;

/// What the calendars answered for one submission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmissionResult {
    /// The root that was submitted; must equal the anchor's root.
    pub root: Hash,
    pub receipts: Vec<Receipt>,
}

/// Move a `Requested` anchor to `Pending`. A rejected call leaves `a` as is.
pub fn record_submission(
    a: &Anchor,
    result: SubmissionResult,
    now: u64,
) -> Result<(Anchor, AnchorEvent), AnchorError> {
    if !matches!(a.state, AnchorState::Requested) {
        return Err(AnchorError::InvalidState);
    }
    if result.root != a.root {
        return Err(AnchorError::RootMismatch);
    }
    if result.receipts.is_empty() {
        return Err(AnchorError::NoReceipts);
    }
    let mut next = a.clone();
    next.state = AnchorState::Pending {
        receipts: result.receipts,
    };
    next.version += 1;
    next.submitted_at = Some(now);
    let event = AnchorEvent::AnchorPending {
        digest_id: a.digest_id.clone(),
    };
    Ok((next, event))
}
