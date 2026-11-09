//! In-memory wiring used by tests (design D1). Fields are public so tests can
//! seed anchors, headers and mirror entries. The digest outbox is not filled by
//! `issue_digest` here (design open point 3): tests call `outbox.push`.
use crate::catalog::MemoryCatalog;
use kyrbeis_anchoring::app::config::WorkerConfig;
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::memory::clock::ManualClock;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::memory::outbox::MemoryAnchorOutbox;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::state::RetryBudget;
use kyrbeis_ledger::{MemoryClock, MemoryDigestStore, MemoryIds, MemoryJournalStore};
use kyrbeis_mirror::memory::MemoryMirror;

/// 2026-01-01T00:00:00Z, where the worker's clock starts.
const ANCHOR_CLOCK_START: u64 = 1_767_225_600;

pub type MemoryWorker =
    AnchorWorker<MemoryAnchorStore, MemoryAnchorOutbox, MemoryCalendar, MemoryHeaders, ManualClock>;

pub struct MemoryWiring {
    pub journal: MemoryJournalStore,
    pub digests: MemoryDigestStore,
    pub anchors: MemoryAnchorStore,
    pub mirror: MemoryMirror,
    pub headers: MemoryHeaders,
    pub clock: MemoryClock,
    pub ids: MemoryIds,
    pub catalog: MemoryCatalog,
    pub outbox: MemoryAnchorOutbox,
    /// The worker's clock (epoch seconds); shared with `worker`.
    pub anchor_clock: ManualClock,
    pub worker: MemoryWorker,
}

impl MemoryWiring {
    pub fn new() -> Self {
        Self::with_calendar(MemoryCalendar::new(Vec::new(), None))
    }

    /// A wiring whose anchor worker talks to `calendar`.
    pub fn with_calendar(calendar: MemoryCalendar) -> Self {
        let anchors = MemoryAnchorStore::new();
        let outbox = MemoryAnchorOutbox::new();
        let headers = MemoryHeaders::new();
        let anchor_clock = ManualClock::new(ANCHOR_CLOCK_START);
        let config = WorkerConfig {
            budget: RetryBudget {
                max_attempts: 5,
                max_age_secs: 0,
            },
            poll_limit: 50,
        };
        let worker = AnchorWorker::new(
            anchors.clone(),
            outbox.clone(),
            calendar,
            headers.clone(),
            anchor_clock.clone(),
            config,
        );
        Self {
            journal: MemoryJournalStore::default(),
            digests: MemoryDigestStore::default(),
            anchors,
            mirror: MemoryMirror::default(),
            headers,
            clock: MemoryClock::default(),
            ids: MemoryIds::default(),
            catalog: MemoryCatalog::new(),
            outbox,
            anchor_clock,
            worker,
        }
    }
}

impl Default for MemoryWiring {
    fn default() -> Self {
        Self::new()
    }
}

crate::impl_backend!(MemoryWiring);
