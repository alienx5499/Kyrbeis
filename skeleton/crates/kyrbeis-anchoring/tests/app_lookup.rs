// The anchor of a digest belongs to the asked ledger (structure-cleanup S3.3).
use kyrbeis_anchoring::app::lookup::anchor_for_ledger;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};

fn requested(id: &str, ledger: &str) -> Anchor {
    Anchor {
        digest_id: DigestId::new(id.to_string()),
        ledger: LedgerId::new(ledger.to_string()),
        root: [3u8; 32],
        state: AnchorState::Requested,
        version: 0,
        attempts: 0,
        requested_at: 10,
        submitted_at: None,
        last_error: None,
    }
}

// proves S3.3: an anchor of another ledger is not returned.
#[tokio::test]
async fn foreign_anchor_filtered() {
    let store = MemoryAnchorStore::new();
    let a = requested("d-1", "acme");
    store.save(&a, None).await.unwrap();
    let own = anchor_for_ledger(&store, &a.ledger, &a.digest_id).await;
    assert_eq!(own, Ok(Some(a.clone())));
    let other = LedgerId::new("other".to_string());
    let foreign = anchor_for_ledger(&store, &other, &a.digest_id).await;
    assert_eq!(foreign, Ok(None));
    let unknown = DigestId::new("nope".to_string());
    assert_eq!(
        anchor_for_ledger(&store, &a.ledger, &unknown).await,
        Ok(None)
    );
}
