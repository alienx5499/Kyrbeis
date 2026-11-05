//! The `request` command: start an anchor for one digest.
//!
//! The domain takes its own plain input, `RequestInput`, because the
//! application-layer `DigestWork` belongs to a later layer; the worker maps
//! `DigestWork` onto this struct.
use super::anchor::Anchor;
use super::events::AnchorEvent;
use super::state::AnchorState;
use kyrbeis_ledger::Hash;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};

/// What the domain needs to know to anchor one digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestInput {
    pub ledger: LedgerId,
    pub digest_id: DigestId,
    pub root: Hash,
}

/// Create a `Requested` anchor at version zero. `now` is epoch seconds.
pub fn request(input: RequestInput, now: u64) -> (Anchor, AnchorEvent) {
    let event = AnchorEvent::AnchorRequested {
        digest_id: input.digest_id.clone(),
        ledger: input.ledger.clone(),
    };
    let anchor = Anchor {
        digest_id: input.digest_id,
        ledger: input.ledger,
        root: input.root,
        state: AnchorState::Requested,
        version: 0,
        attempts: 0,
        requested_at: now,
        submitted_at: None,
        last_error: None,
    };
    (anchor, event)
}
