//! S5: anchoring faults are typed (structure-cleanup S5.1 to S5.3).
use kyrbeis_anchoring::app::config::WorkerConfig;
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::fault::UpgradeFault;
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::memory::clock::ManualClock;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::memory::outbox::MemoryAnchorOutbox;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::app::report::TickReport;
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::error::AnchorError;
use kyrbeis_anchoring::domain::receipts::encode_receipts;
use kyrbeis_anchoring::domain::request::{RequestInput, request};
use kyrbeis_anchoring::domain::state::{BlockHeader, RetryBudget};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use kyrbeis_ots::proof::{Attestation, Node, Proof, Receipt};

const ROOT: [u8; 32] = [4u8; 32];
const HEIGHT: u64 = 800_000;

// proves S5.1
#[tokio::test]
async fn anchor_conflict_is_typed() {
    let input = RequestInput {
        ledger: LedgerId::new("acme".to_string()),
        digest_id: DigestId::new("d-1".to_string()),
        root: [9u8; 32],
    };
    let (a, _) = request(input, 1_767_225_600);
    let store = MemoryAnchorStore::new();
    store.save(&a, None).await.unwrap();
    // An insert over an existing row, and an update at a stale version.
    let again = store.save(&a, None).await.unwrap_err();
    let stale = store.save(&a, Some(a.version + 7)).await.unwrap_err();
    assert_eq!(again, AnchoringError::StoreConflict);
    assert_eq!(stale, AnchoringError::StoreConflict);
}

fn worker(
    root: [u8; 32],
    upgrade: Option<Vec<u8>>,
    headers: MemoryHeaders,
) -> impl std::future::Future<Output = TickReport> {
    let (store, outbox) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
    let calendar = MemoryCalendar::new(
        vec![Receipt {
            calendar: "https://cal.example".to_string(),
            bytes: vec![1, 2, 3],
        }],
        upgrade,
    );
    let config = WorkerConfig {
        budget: RetryBudget {
            max_attempts: 5,
            max_age_secs: 0,
        },
        poll_limit: 50,
    };
    let digest = Digest {
        tip_seq: RevisionSeq(1),
        tree_size: 1,
        root,
        issued_at: "2026-01-01T00:00:00Z".to_string(),
    };
    outbox.push(
        &LedgerId::new("a".to_string()),
        &DigestId::new("d-1".to_string()),
        &digest,
    );
    let w = AnchorWorker::new(
        store,
        outbox,
        calendar,
        headers,
        ManualClock::new(1_767_225_600),
        config,
    );
    async move {
        w.tick().await.unwrap(); // submits
        w.tick().await.unwrap() // upgrades
    }
}

fn leaf_proof(digest: [u8; 32]) -> Vec<u8> {
    kyrbeis_ots::serialize::serialize(&Proof {
        digest,
        tree: Node::Attest(Attestation::Bitcoin { height: HEIGHT }),
    })
}

// proves S5.2
#[tokio::test]
async fn upgrade_fault_is_typed() {
    // Parse: the calendar returns bytes that are not a proof.
    let f = worker(ROOT, Some(vec![0xff, 0x00]), MemoryHeaders::new());
    assert_eq!(f.await.errors, vec![UpgradeFault::Parse]);

    // Verify: the proof parses but stamps another digest.
    let f = worker(ROOT, Some(leaf_proof([5u8; 32])), MemoryHeaders::new());
    assert_eq!(f.await.errors, vec![UpgradeFault::Verify]);

    // Domain: the proof verifies, but no header confirms it.
    let headers = MemoryHeaders::new();
    headers.set(
        HEIGHT,
        BlockHeader {
            merkle_root: [0xee; 32],
            block_hash: [9u8; 32],
        },
    );
    let f = worker(ROOT, Some(leaf_proof(ROOT)), headers);
    assert_eq!(
        f.await.errors,
        vec![UpgradeFault::Domain(AnchorError::HeaderRefused)]
    );
}

// proves S5.2: the calendar fault, in `Answer::Failed`.
#[tokio::test]
async fn upgrade_fault_calendar_is_typed() {
    let (store, outbox) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
    let calendar = MemoryCalendar::new(
        vec![Receipt {
            calendar: "https://cal.example".to_string(),
            bytes: vec![1],
        }],
        None,
    );
    let config = WorkerConfig {
        budget: RetryBudget {
            max_attempts: 5,
            max_age_secs: 0,
        },
        poll_limit: 50,
    };
    let digest = Digest {
        tip_seq: RevisionSeq(1),
        tree_size: 1,
        root: ROOT,
        issued_at: "2026-01-01T00:00:00Z".to_string(),
    };
    outbox.push(
        &LedgerId::new("a".to_string()),
        &DigestId::new("d-1".to_string()),
        &digest,
    );
    let w = AnchorWorker::new(
        store,
        outbox,
        calendar.clone(),
        MemoryHeaders::new(),
        ManualClock::new(1_767_225_600),
        config,
    );
    w.tick().await.unwrap();
    calendar.fail_next();
    assert_eq!(w.tick().await.unwrap().errors, vec![UpgradeFault::Calendar]);
}

// proves S5.3
#[test]
fn receipt_length_overflow_is_error() {
    // Zeroed pages are not touched: the length check runs before any copy.
    let big = Receipt {
        calendar: "c".to_string(),
        bytes: vec![0u8; u32::MAX as usize + 1],
    };
    assert_eq!(encode_receipts(&[big]), Err(AnchorError::FieldTooLong));
    let ok = encode_receipts(&[]).unwrap();
    assert_eq!(ok, vec![0, 0, 0, 0]);
}
