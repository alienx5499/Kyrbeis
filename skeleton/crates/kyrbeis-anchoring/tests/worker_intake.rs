//! Worker intake (ANC-11.1, ANC-11.2, ANC-11.4, ANC-16.4).
use kyrbeis_anchoring::app::config::WorkerConfig;
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::memory::clock::ManualClock;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::memory::outbox::MemoryAnchorOutbox;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::{AnchorOutbox, AnchorStore, DigestWork};
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::events::AnchorEvent;
use kyrbeis_anchoring::domain::state::{AnchorState, RetryBudget};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use std::sync::{Arc, Mutex};

const CONFLICT: AnchoringError = AnchoringError::StoreConflict;
// 2026-01-01T00:00:00Z
const NOW: u64 = 1_767_225_600;

fn ledger() -> LedgerId {
    LedgerId::new("acme".to_string())
}
fn did(s: &str) -> DigestId {
    DigestId::new(s.to_string())
}
fn digest(root: u8) -> Digest {
    Digest {
        tip_seq: RevisionSeq(1),
        tree_size: 1,
        root: [root; 32],
        issued_at: "2026-01-01T00:00:00Z".to_string(),
    }
}
fn config() -> WorkerConfig {
    WorkerConfig {
        budget: RetryBudget {
            max_attempts: 3,
            max_age_secs: 100,
        },
        poll_limit: 10,
    }
}
fn pending_anchor(id: &str) -> Anchor {
    Anchor {
        digest_id: did(id),
        ledger: ledger(),
        root: [9; 32],
        state: AnchorState::Pending { receipts: vec![] },
        version: 1,
        attempts: 0,
        requested_at: NOW,
        submitted_at: Some(NOW),
        last_error: None,
    }
}

/// Since task 6.5 a Requested anchor is submitted in the same tick unless its
/// ledger is inside the submission gap. These intake tests look at the
/// Requested state, so a Pending anchor submitted "now" holds the gap shut.
async fn hold_gap(store: &MemoryAnchorStore) {
    let mut blocker = pending_anchor("blocker");
    blocker.version = 0;
    store.save(&blocker, None).await.unwrap();
    blocker.version = 1;
    store.save(&blocker, Some(0)).await.unwrap();
}

type Worker<S, O> = AnchorWorker<S, O, MemoryCalendar, MemoryHeaders, ManualClock>;
fn worker<S: AnchorStore, O: AnchorOutbox>(s: S, o: O) -> Worker<S, O> {
    AnchorWorker::new(
        s,
        o,
        MemoryCalendar::new(vec![], None),
        MemoryHeaders::new(),
        ManualClock::new(NOW),
        config(),
    )
}

#[tokio::test]
async fn new_digest_becomes_one_requested_anchor_and_stays_unacknowledged() {
    // proves ANC-11.2
    let (store, outbox) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
    hold_gap(&store).await;
    let id = outbox.push(&ledger(), &did("d-1"), &digest(7));
    let w = worker(store.clone(), outbox.clone());
    let report = w.tick().await.unwrap();
    assert_eq!(
        report.events,
        vec![AnchorEvent::AnchorRequested {
            digest_id: did("d-1"),
            ledger: ledger()
        }]
    );
    assert!(report.errors.is_empty());
    let a = store.get(&did("d-1")).await.unwrap().unwrap();
    assert_eq!(a.state, AnchorState::Requested);
    assert_eq!((a.version, a.root, a.requested_at), (0, [7; 32], NOW));
    assert!(!outbox.is_acked(id));
}

#[tokio::test]
async fn duplicate_delivery_gives_one_anchor_and_changes_nothing() {
    // proves ANC-11.2
    let (store, outbox) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
    hold_gap(&store).await;
    outbox.push(&ledger(), &did("d-1"), &digest(7));
    outbox.push(&ledger(), &did("d-1"), &digest(7));
    let w = worker(store.clone(), outbox.clone());
    let first = w.tick().await.unwrap();
    assert_eq!(first.events.len(), 1);
    let before = store.get(&did("d-1")).await.unwrap();
    let second = w.tick().await.unwrap();
    assert!(second.events.is_empty() && second.errors.is_empty());
    assert_eq!(store.get(&did("d-1")).await.unwrap(), before);
}

#[tokio::test]
async fn work_for_an_anchor_past_requested_is_acknowledged() {
    // proves ANC-11.1
    let (store, outbox) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
    let a = pending_anchor("d-1");
    store.save(&a, None).await.unwrap_err(); // version 1 cannot insert
    let mut zero = a.clone();
    zero.version = 0;
    store.save(&zero, None).await.unwrap();
    store.save(&a, Some(0)).await.unwrap();
    let id = outbox.push(&ledger(), &did("d-1"), &digest(9));
    let report = worker(store.clone(), outbox.clone()).tick().await.unwrap();
    assert!(report.events.is_empty());
    assert!(outbox.is_acked(id));
    assert_eq!(store.get(&did("d-1")).await.unwrap(), Some(a));
}

/// Outbox that records, at ack time, whether the store already holds the anchor.
#[derive(Clone)]
struct SpyOutbox {
    inner: MemoryAnchorOutbox,
    store: MemoryAnchorStore,
    seen: Arc<Mutex<Vec<(i64, bool)>>>,
}
impl AnchorOutbox for SpyOutbox {
    async fn poll(&self, limit: u32) -> Result<Vec<DigestWork>, AnchoringError> {
        self.inner.poll(limit).await
    }
    async fn ack(&self, outbox_id: i64) -> Result<(), AnchoringError> {
        let works = self.inner.poll(100).await?;
        let work = works.iter().find(|w| w.outbox_id == outbox_id).unwrap();
        let present = self.store.get(&work.digest_id).await?.is_some();
        self.seen.lock().unwrap().push((outbox_id, present));
        self.inner.ack(outbox_id).await
    }
}

#[tokio::test]
async fn ack_happens_only_after_the_anchor_is_in_the_store() {
    // proves ANC-11.1
    let (store, inner) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
    let mut zero = pending_anchor("d-1");
    zero.version = 0;
    store.save(&zero, None).await.unwrap();
    zero.version = 1;
    zero.state = AnchorState::Failed {
        reason: "x".to_string(),
    };
    store.save(&zero, Some(0)).await.unwrap();
    let id = inner.push(&ledger(), &did("d-1"), &digest(9));
    let spy = SpyOutbox {
        inner: inner.clone(),
        store: store.clone(),
        seen: Arc::default(),
    };
    worker(store, spy.clone()).tick().await.unwrap();
    assert_eq!(*spy.seen.lock().unwrap(), vec![(id, true)]);
}

/// Store whose first save loses a race: a competitor stores the anchor first.
#[derive(Clone)]
struct RacyStore {
    inner: MemoryAnchorStore,
    raced: Arc<Mutex<bool>>,
    gets: Arc<Mutex<usize>>,
}
impl AnchorStore for RacyStore {
    async fn get(&self, id: &DigestId) -> Result<Option<Anchor>, AnchoringError> {
        *self.gets.lock().unwrap() += 1;
        self.inner.get(id).await
    }
    async fn save(&self, a: &Anchor, expected: Option<u64>) -> Result<(), AnchoringError> {
        let first = !std::mem::replace(&mut *self.raced.lock().unwrap(), true);
        if first {
            self.inner.save(a, expected).await?;
            return Err(CONFLICT);
        }
        self.inner.save(a, expected).await
    }
    async fn list_pending(&self, limit: u32) -> Result<Vec<Anchor>, AnchoringError> {
        self.inner.list_pending(limit).await
    }
    async fn last_submitted_at(&self, l: &LedgerId) -> Result<Option<u64>, AnchoringError> {
        self.inner.last_submitted_at(l).await
    }
}

#[tokio::test]
async fn version_conflict_skips_the_work_and_leaves_it_unacknowledged() {
    // proves ANC-11.4
    let outbox = MemoryAnchorOutbox::new();
    let inner = MemoryAnchorStore::new();
    let gets = Arc::new(Mutex::new(0));
    let store = RacyStore {
        inner: inner.clone(),
        raced: Arc::default(),
        gets: gets.clone(),
    };
    hold_gap(&inner).await;
    let id = outbox.push(&ledger(), &did("d-1"), &digest(7));
    let w = worker(store, outbox.clone());
    let report = w.tick().await.unwrap();
    assert!(report.events.is_empty());
    assert_eq!(report.errors.len(), 1);
    // Intake reads once and submit reads once; the conflict adds no reload, because the
    // next tick reads every anchor fresh anyway.
    assert_eq!(*gets.lock().unwrap(), 2);
    assert!(!outbox.is_acked(id));
    assert_eq!(inner.get(&did("d-1")).await.unwrap().unwrap().version, 0);
    let again = w.tick().await.unwrap();
    assert!(again.events.is_empty() && again.errors.is_empty());
    assert!(!outbox.is_acked(id));
}

#[tokio::test]
async fn store_failure_aborts_the_tick_without_ack() {
    // proves ANC-11.1: a non-conflict save error aborts the tick, no ack
    #[derive(Clone)]
    struct Broken(MemoryAnchorStore);
    impl AnchorStore for Broken {
        async fn get(&self, id: &DigestId) -> Result<Option<Anchor>, AnchoringError> {
            self.0.get(id).await
        }
        async fn save(&self, _: &Anchor, _: Option<u64>) -> Result<(), AnchoringError> {
            Err(AnchoringError::Port("down".to_string()))
        }
        async fn list_pending(&self, l: u32) -> Result<Vec<Anchor>, AnchoringError> {
            self.0.list_pending(l).await
        }
        async fn last_submitted_at(&self, l: &LedgerId) -> Result<Option<u64>, AnchoringError> {
            self.0.last_submitted_at(l).await
        }
    }
    let outbox = MemoryAnchorOutbox::new();
    let id = outbox.push(&ledger(), &did("d-1"), &digest(7));
    let w = worker(Broken(MemoryAnchorStore::new()), outbox.clone());
    assert_eq!(
        w.tick().await,
        Err(AnchoringError::Port("down".to_string()))
    );
    assert!(!outbox.is_acked(id));
}
