//! Worker submit step (ANC-6.4, ANC-7.1, ANC-7.2, ANC-7.3, ANC-11.3).
use kyrbeis_anchoring::app::config::{SUBMISSION_GAP_SECS, WorkerConfig};
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::memory::clock::ManualClock;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::memory::outbox::MemoryAnchorOutbox;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::events::AnchorEvent;
use kyrbeis_anchoring::domain::state::{AnchorState, RetryBudget};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use kyrbeis_ots::proof::Receipt;

const NOW: u64 = 1_767_225_600; // 2026-01-01T00:00:00Z

fn ledger(s: &str) -> LedgerId {
    LedgerId::new(s.to_string())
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
fn receipts() -> Vec<Receipt> {
    vec![Receipt {
        calendar: "https://cal.example".to_string(),
        bytes: vec![1, 2, 3],
    }]
}
struct Rig {
    store: MemoryAnchorStore,
    outbox: MemoryAnchorOutbox,
    calendar: MemoryCalendar,
    clock: ManualClock,
    worker: AnchorWorker<
        MemoryAnchorStore,
        MemoryAnchorOutbox,
        MemoryCalendar,
        MemoryHeaders,
        ManualClock,
    >,
}
fn rig(max_attempts: u32) -> Rig {
    let (store, outbox) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
    let (calendar, clock) = (MemoryCalendar::new(receipts(), None), ManualClock::new(NOW));
    let config = WorkerConfig {
        budget: RetryBudget {
            max_attempts,
            max_age_secs: 0,
        },
        poll_limit: 50,
    };
    let worker = AnchorWorker::new(
        store.clone(),
        outbox.clone(),
        calendar.clone(),
        MemoryHeaders::new(),
        clock.clone(),
        config,
    );
    Rig {
        store,
        outbox,
        calendar,
        clock,
        worker,
    }
}
async fn state(r: &Rig, id: &str) -> AnchorState {
    r.store.get(&did(id)).await.unwrap().unwrap().state
}

#[tokio::test]
async fn success_makes_the_anchor_pending_and_acknowledges_its_event() {
    // proves ANC-7.1
    let r = rig(5);
    let id = r.outbox.push(&ledger("a"), &did("d-1"), &digest(1));
    let report = r.worker.tick().await.unwrap();
    assert!(report.errors.is_empty());
    assert!(report.events.contains(&AnchorEvent::AnchorPending {
        digest_id: did("d-1")
    }));
    assert_eq!(
        state(&r, "d-1").await,
        AnchorState::Pending {
            receipts: receipts()
        }
    );
    let a = r.store.get(&did("d-1")).await.unwrap().unwrap();
    assert_eq!((a.version, a.submitted_at), (1, Some(NOW)));
    assert!(r.outbox.is_acked(id));
}

#[tokio::test]
async fn calendar_down_keeps_requested_counts_the_attempt_and_leaves_the_event() {
    // proves ANC-6.4, ANC-11.3
    let r = rig(5);
    let id = r.outbox.push(&ledger("a"), &did("d-1"), &digest(1));
    r.calendar.fail_next();
    let report = r.worker.tick().await.unwrap();
    assert_eq!(report.errors.len(), 1);
    let a = r.store.get(&did("d-1")).await.unwrap().unwrap();
    assert_eq!((a.state, a.attempts), (AnchorState::Requested, 1));
    assert!(a.last_error.is_some());
    assert!(!r.outbox.is_acked(id));
    // The tick continues next time and the calendar is back: it submits.
    let report = r.worker.tick().await.unwrap();
    assert!(report.errors.is_empty());
    assert!(matches!(
        state(&r, "d-1").await,
        AnchorState::Pending { .. }
    ));
    assert!(r.outbox.is_acked(id));
}

#[tokio::test]
async fn one_ledger_failing_does_not_stop_another() {
    // proves ANC-11.3
    let r = rig(5);
    r.outbox.push(&ledger("a"), &did("d-a"), &digest(1));
    r.outbox.push(&ledger("b"), &did("d-b"), &digest(2));
    r.calendar.fail_next(); // consumed by ledger a, the first submission
    let report = r.worker.tick().await.unwrap();
    assert_eq!(report.errors.len(), 1);
    assert_eq!(state(&r, "d-a").await, AnchorState::Requested);
    assert!(matches!(
        state(&r, "d-b").await,
        AnchorState::Pending { .. }
    ));
}

#[tokio::test]
async fn used_up_budget_fails_the_anchor_and_acknowledges_its_event() {
    // proves ANC-6.4, ANC-11.3
    let r = rig(1);
    let id = r.outbox.push(&ledger("a"), &did("d-1"), &digest(1));
    r.calendar.fail_next();
    let report = r.worker.tick().await.unwrap();
    assert!(matches!(state(&r, "d-1").await, AnchorState::Failed { .. }));
    assert!(
        report
            .events
            .iter()
            .any(|e| matches!(e, AnchorEvent::AnchorFailed { .. }))
    );
    assert!(r.outbox.is_acked(id));
}

#[tokio::test]
async fn gap_holds_the_second_digest_until_an_hour_has_passed() {
    // proves ANC-7.1, ANC-7.2
    let r = rig(5);
    let (i1, i2) = (
        r.outbox.push(&ledger("a"), &did("d-1"), &digest(1)),
        r.outbox.push(&ledger("a"), &did("d-2"), &digest(2)),
    );
    r.worker.tick().await.unwrap();
    assert!(matches!(
        state(&r, "d-1").await,
        AnchorState::Pending { .. }
    ));
    assert_eq!(state(&r, "d-2").await, AnchorState::Requested);
    assert!(r.outbox.is_acked(i1) && !r.outbox.is_acked(i2));
    r.clock.advance(SUBMISSION_GAP_SECS - 1);
    r.worker.tick().await.unwrap();
    assert_eq!(state(&r, "d-2").await, AnchorState::Requested);
    r.clock.advance(1);
    r.worker.tick().await.unwrap();
    assert!(matches!(
        state(&r, "d-2").await,
        AnchorState::Pending { .. }
    ));
    assert!(r.outbox.is_acked(i2));
}

#[tokio::test]
async fn oldest_outbox_id_goes_first_and_ledgers_are_independent() {
    // proves ANC-7.3
    let r = rig(5);
    r.outbox.push(&ledger("a"), &did("a-1"), &digest(1));
    r.outbox.push(&ledger("b"), &did("b-1"), &digest(2));
    r.outbox.push(&ledger("a"), &did("a-2"), &digest(3));
    r.worker.tick().await.unwrap();
    assert!(matches!(
        state(&r, "a-1").await,
        AnchorState::Pending { .. }
    ));
    assert!(matches!(
        state(&r, "b-1").await,
        AnchorState::Pending { .. }
    ));
    assert_eq!(state(&r, "a-2").await, AnchorState::Requested);
}
