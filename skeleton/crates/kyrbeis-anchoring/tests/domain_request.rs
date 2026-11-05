//! `request` examples (ANC-2.1).
use kyrbeis_anchoring::domain::events::AnchorEvent;
use kyrbeis_anchoring::domain::request::{RequestInput, request};
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};

fn input() -> RequestInput {
    RequestInput {
        ledger: LedgerId::new("acme".to_string()),
        digest_id: DigestId::new("d-1".to_string()),
        root: [7u8; 32],
    }
}

#[test]
fn request_creates_requested_anchor_at_version_zero() {
    let (a, ev) = request(input(), 1_000);
    assert_eq!(a.state, AnchorState::Requested);
    assert_eq!(a.version, 0);
    assert_eq!(a.attempts, 0);
    assert_eq!(a.root, [7u8; 32]);
    assert_eq!(a.requested_at, 1_000);
    assert_eq!(a.submitted_at, None);
    assert_eq!(a.last_error, None);
    assert_eq!(
        ev,
        AnchorEvent::AnchorRequested {
            digest_id: DigestId::new("d-1".to_string()),
            ledger: LedgerId::new("acme".to_string()),
        }
    );
}
