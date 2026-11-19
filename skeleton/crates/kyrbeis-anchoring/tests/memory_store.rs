//! Memory anchor store (ANC-12.1, ANC-12.2, ANC-12.3).
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ots::proof::Receipt;

fn anchor(id: &str, ledger: &str, state: AnchorState, submitted: Option<u64>) -> Anchor {
    Anchor {
        digest_id: DigestId::new(id.to_string()),
        ledger: LedgerId::new(ledger.to_string()),
        root: [3u8; 32],
        state,
        version: 0,
        attempts: 0,
        requested_at: 10,
        submitted_at: submitted,
        last_error: None,
    }
}

fn pending(id: &str, ledger: &str, submitted: u64) -> Anchor {
    let r = Receipt {
        calendar: "https://c.example".to_string(),
        bytes: vec![1, 2],
    };
    anchor(
        id,
        ledger,
        AnchorState::Pending { receipts: vec![r] },
        Some(submitted),
    )
}

const CONFLICT: AnchoringError = AnchoringError::StoreConflict;

#[tokio::test]
async fn round_trip_insert_get_update() {
    // proves ANC-12.1
    let s = MemoryAnchorStore::new();
    let mut a = anchor("d-1", "acme", AnchorState::Requested, None);
    s.save(&a, None).await.unwrap();
    assert_eq!(s.get(&a.digest_id).await.unwrap(), Some(a.clone()));
    a.version = 1;
    a.attempts = 2;
    s.save(&a, Some(0)).await.unwrap();
    assert_eq!(s.get(&a.digest_id).await.unwrap(), Some(a));
    let missing = DigestId::new("nope".to_string());
    assert_eq!(s.get(&missing).await.unwrap(), None);
}

#[tokio::test]
async fn insert_twice_conflicts_and_keeps_first() {
    // proves ANC-12.3
    let s = MemoryAnchorStore::new();
    let a = anchor("d-1", "acme", AnchorState::Requested, None);
    s.save(&a, None).await.unwrap();
    let mut b = a.clone();
    b.attempts = 9;
    assert_eq!(s.save(&b, None).await, Err(CONFLICT));
    assert_eq!(s.get(&a.digest_id).await.unwrap(), Some(a));
}

#[tokio::test]
async fn insert_requires_version_zero() {
    // proves ANC-12.3
    let s = MemoryAnchorStore::new();
    let mut a = anchor("d-1", "acme", AnchorState::Requested, None);
    a.version = 3;
    assert_eq!(s.save(&a, None).await, Err(CONFLICT));
    assert_eq!(s.get(&a.digest_id).await.unwrap(), None);
}

#[tokio::test]
async fn stale_expected_version_conflicts_and_stores_nothing() {
    // proves ANC-12.3
    let s = MemoryAnchorStore::new();
    let a = anchor("d-1", "acme", AnchorState::Requested, None);
    s.save(&a, None).await.unwrap();
    let mut b = a.clone();
    b.version = 1;
    b.attempts = 5;
    assert_eq!(s.save(&b, Some(4)).await, Err(CONFLICT));
    assert_eq!(s.get(&a.digest_id).await.unwrap(), Some(a));
}

#[tokio::test]
async fn update_of_missing_row_conflicts() {
    // proves ANC-12.3
    let s = MemoryAnchorStore::new();
    let a = anchor("d-1", "acme", AnchorState::Requested, None);
    assert_eq!(s.save(&a, Some(0)).await, Err(CONFLICT));
}

#[tokio::test]
async fn list_pending_returns_only_pending_up_to_limit() {
    // proves ANC-12.1
    let s = MemoryAnchorStore::new();
    s.save(&anchor("d-0", "acme", AnchorState::Requested, None), None)
        .await
        .unwrap();
    s.save(&pending("d-1", "acme", 5), None).await.unwrap();
    s.save(&pending("d-2", "acme", 6), None).await.unwrap();
    let failed = AnchorState::Failed {
        reason: "x".to_string(),
    };
    s.save(&anchor("d-3", "acme", failed, None), None)
        .await
        .unwrap();
    let all = s.list_pending(10).await.unwrap();
    let ids: Vec<&str> = all.iter().map(|a| a.digest_id.as_str()).collect();
    assert_eq!(ids, ["d-1", "d-2"]);
    assert_eq!(s.list_pending(1).await.unwrap().len(), 1);
}

#[tokio::test]
async fn last_submitted_at_is_latest_per_ledger() {
    // proves ANC-12.1
    let s = MemoryAnchorStore::new();
    let acme = LedgerId::new("acme".to_string());
    let other = LedgerId::new("other".to_string());
    assert_eq!(s.last_submitted_at(&acme).await.unwrap(), None);
    s.save(&anchor("d-0", "acme", AnchorState::Requested, None), None)
        .await
        .unwrap();
    assert_eq!(s.last_submitted_at(&acme).await.unwrap(), None);
    s.save(&pending("d-1", "acme", 50), None).await.unwrap();
    s.save(&pending("d-2", "acme", 40), None).await.unwrap();
    s.save(&pending("d-3", "other", 99), None).await.unwrap();
    assert_eq!(s.last_submitted_at(&acme).await.unwrap(), Some(50));
    assert_eq!(s.last_submitted_at(&other).await.unwrap(), Some(99));
}

// The default `get_many` returns the stored anchors for the asked ids, in the
// asked order, and skips ids with no anchor.
#[tokio::test]
async fn get_many_returns_only_stored_anchors_in_order() {
    let s = MemoryAnchorStore::new();
    let a = anchor("d1", "l", AnchorState::Requested, None);
    let b = anchor("d2", "l", AnchorState::Requested, None);
    s.save(&a, None).await.expect("a");
    s.save(&b, None).await.expect("b");
    let ids = [
        DigestId::new("d2".to_string()),
        DigestId::new("missing".to_string()),
        DigestId::new("d1".to_string()),
    ];
    assert_eq!(s.get_many(&ids).await.expect("many"), vec![b, a]);
    assert_eq!(s.get_many(&[]).await.expect("none"), Vec::<Anchor>::new());
}
