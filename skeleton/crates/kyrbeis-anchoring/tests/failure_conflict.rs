//! Two writers counting a failure on the same anchor: the second must conflict
//! instead of overwriting the first (ANC-12.3, lost update on `attempts`).
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::failure::record_attempt_failure;
use kyrbeis_anchoring::domain::request::{RequestInput, request};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};

#[tokio::test]
async fn second_concurrent_failure_count_is_a_version_conflict() {
    let input = RequestInput {
        ledger: LedgerId::new("acme".to_string()),
        digest_id: DigestId::new("d-1".to_string()),
        root: [9u8; 32],
    };
    let (a, _) = request(input, 1_767_225_600);
    let store = MemoryAnchorStore::new();
    store.save(&a, None).await.unwrap();

    let first = record_attempt_failure(&a, "worker one".to_string()).unwrap();
    let second = record_attempt_failure(&a, "worker two".to_string()).unwrap();
    store.save(&first, Some(a.version)).await.unwrap();
    assert!(store.save(&second, Some(a.version)).await.is_err());

    let stored = store.get(&a.digest_id).await.unwrap().unwrap();
    assert_eq!(stored.attempts, 1);
    assert_eq!(stored.last_error.as_deref(), Some("worker one"));
}
