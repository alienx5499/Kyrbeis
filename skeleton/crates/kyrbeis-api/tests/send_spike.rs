// proves API-1.5: the Backend futures are Send for the concrete memory wiring,
// so a handler or tokio::spawn can drive them through `Arc<dyn Backend>`.
use kyrbeis_api::backend::Backend;
use kyrbeis_api::memory_wiring::MemoryWiring;
use std::sync::Arc;

fn assert_send<T: Send>(_: &T) {}

#[test]
fn backend_futures_are_send_for_memory_wiring() {
    let wiring = MemoryWiring::new();
    let backend: &dyn Backend = &wiring;
    assert_send(&backend.create_ledger("spike".to_string()));
    let id = kyrbeis_ledger::domain::journal::LedgerId::new("ledger-1".to_string());
    assert_send(&backend.issue_digest(&id));
}

#[tokio::test]
async fn spawned_task_creates_ledger_and_digest_through_dyn_backend() {
    let backend: Arc<dyn Backend> = Arc::new(MemoryWiring::new());
    let b = Arc::clone(&backend);
    let ledger = tokio::spawn(async move { b.create_ledger("spike".to_string()).await })
        .await
        .expect("task joins")
        .expect("ledger created");
    // An empty ledger has nothing to digest: the error is returned, not a panic.
    let b = Arc::clone(&backend);
    let l = ledger.clone();
    let digest = tokio::spawn(async move { b.issue_digest(&l).await })
        .await
        .expect("task joins");
    assert!(digest.is_err());
}
