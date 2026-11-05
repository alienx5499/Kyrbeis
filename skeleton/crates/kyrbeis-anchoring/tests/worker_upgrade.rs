//! Worker upgrade and fail steps (ANC-5.1, ANC-5.2, ANC-6.3, ANC-11.1, ANC-16.4).
use kyrbeis_anchoring::app::config::WorkerConfig;
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::memory::clock::ManualClock;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::memory::outbox::MemoryAnchorOutbox;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::events::AnchorEvent;
use kyrbeis_anchoring::domain::state::{AnchorState, BlockHeader, RetryBudget};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use kyrbeis_ots::proof::{Attestation, Node, Op, Proof, Receipt};
use sha2::{Digest as _, Sha256};

const NOW: u64 = 1_767_225_600; // 2026-01-01T00:00:00Z
const ROOT: [u8; 32] = [4u8; 32];
const HEIGHT: u64 = 800_000;

type Worker =
    AnchorWorker<MemoryAnchorStore, MemoryAnchorOutbox, MemoryCalendar, MemoryHeaders, ManualClock>;
struct Rig {
    store: MemoryAnchorStore,
    outbox: MemoryAnchorOutbox,
    headers: MemoryHeaders,
    worker: Worker,
}

fn did() -> DigestId {
    DigestId::new("d-1".to_string())
}
fn digest(root: [u8; 32]) -> Digest {
    Digest {
        tip_seq: RevisionSeq(1),
        tree_size: 1,
        root,
        issued_at: "2026-01-01T00:00:00Z".to_string(),
    }
}
fn receipts() -> Vec<Receipt> {
    vec![Receipt {
        calendar: "https://cal.example".to_string(),
        bytes: vec![1, 2, 3],
    }]
}
/// root, append salt, sha256, Bitcoin leaf; the proof and its hand-folded root.
fn synthetic(root: [u8; 32], height: u64) -> (Vec<u8>, [u8; 32]) {
    let salt = b"salt".to_vec();
    let folded: [u8; 32] = Sha256::digest([root.as_slice(), salt.as_slice()].concat()).into();
    let tree = Node::Step {
        op: Op::Append(salt),
        next: Box::new(Node::Step {
            op: Op::Sha256,
            next: Box::new(Node::Attest(Attestation::Bitcoin { height })),
        }),
    };
    (
        kyrbeis_ots::serialize::serialize(&Proof { digest: root, tree }),
        folded,
    )
}
fn header(merkle_root: [u8; 32]) -> BlockHeader {
    BlockHeader {
        merkle_root,
        block_hash: [9u8; 32],
    }
}
fn rig(root: [u8; 32], upgrade: Option<Vec<u8>>, max_attempts: u32) -> (Rig, MemoryCalendar, i64) {
    let (store, outbox) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
    let (headers, clock) = (MemoryHeaders::new(), ManualClock::new(NOW));
    let calendar = MemoryCalendar::new(receipts(), upgrade);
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
        headers.clone(),
        clock,
        config,
    );
    let id = outbox.push(&LedgerId::new("a".to_string()), &did(), &digest(root));
    (
        Rig {
            store,
            outbox,
            headers,
            worker,
        },
        calendar,
        id,
    )
}
async fn anchor(r: &Rig) -> kyrbeis_anchoring::domain::anchor::Anchor {
    r.store.get(&did()).await.unwrap().unwrap()
}

#[tokio::test]
async fn synthetic_proof_and_matching_header_confirm_the_anchor() {
    // proves ANC-5.1, ANC-5.2, ANC-11.1, ANC-16.4
    let (bytes, merkle) = synthetic(ROOT, HEIGHT);
    let (r, _, id) = rig(ROOT, Some(bytes.clone()), 5);
    r.headers.set(HEIGHT, header(merkle));
    let report = r.worker.tick().await.unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(report.events.contains(&AnchorEvent::AnchorConfirmed {
        digest_id: did(),
        bitcoin_height: HEIGHT
    }));
    assert_eq!(
        anchor(&r).await.state,
        AnchorState::Confirmed {
            bitcoin_height: HEIGHT,
            bitcoin_block_hash: [9u8; 32],
            proof_bytes: bytes
        }
    );
    // Intake acknowledges the settled anchor's event on the next tick.
    r.worker.tick().await.unwrap();
    assert!(r.outbox.is_acked(id));
}

#[tokio::test]
async fn fixture_proof_confirms_when_the_fixture_exists() {
    // proves ANC-16.4
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../kyrbeis-ots/tests/fixtures/confirmed.ots"
    );
    let Ok(bytes) = std::fs::read(path) else {
        eprintln!("skipped: confirmed.ots fixture not present");
        return;
    };
    let proof = kyrbeis_ots::parse::parse(&bytes).unwrap();
    let reached = kyrbeis_ots::verify::verify(&proof, &proof.digest).unwrap();
    let Some((height, merkle)) = reached.iter().find_map(|x| match x.attestation {
        Attestation::Bitcoin { height } => Some((height, x.message.clone())),
        _ => None,
    }) else {
        eprintln!("skipped: fixture has no Bitcoin attestation");
        return;
    };
    let merkle: [u8; 32] = merkle.try_into().unwrap();
    let (r, _, _) = rig(proof.digest, Some(bytes), 5);
    r.headers.set(height, header(merkle));
    r.worker.tick().await.unwrap();
    assert!(matches!(
        anchor(&r).await.state,
        AnchorState::Confirmed { .. }
    ));
}

#[tokio::test]
async fn wrong_header_height_is_refused_and_counts_an_attempt() {
    // proves ANC-5.2, ANC-6.3
    let (bytes, merkle) = synthetic(ROOT, HEIGHT);
    let (r, _, _) = rig(ROOT, Some(bytes), 5);
    r.headers.set(HEIGHT + 1, header(merkle));
    let report = r.worker.tick().await.unwrap();
    assert_eq!(report.errors.len(), 1);
    let a = anchor(&r).await;
    assert!(matches!(a.state, AnchorState::Pending { .. }));
    assert_eq!(a.attempts, 1);
}

#[tokio::test]
async fn wrong_merkle_root_is_refused_and_counts_an_attempt() {
    // proves ANC-5.2, ANC-6.3
    let (bytes, _) = synthetic(ROOT, HEIGHT);
    let (r, _, _) = rig(ROOT, Some(bytes), 5);
    r.headers.set(HEIGHT, header([0xee; 32]));
    let report = r.worker.tick().await.unwrap();
    assert_eq!(report.errors.len(), 1);
    let a = anchor(&r).await;
    assert!(matches!(a.state, AnchorState::Pending { .. }));
    assert_eq!(a.attempts, 1);
}

#[tokio::test]
async fn calendar_without_a_proof_keeps_pending_and_counts_nothing() {
    // proves ANC-5.1
    let (r, _, _) = rig(ROOT, None, 5);
    let report = r.worker.tick().await.unwrap();
    assert!(report.errors.is_empty());
    let a = anchor(&r).await;
    assert!(matches!(a.state, AnchorState::Pending { .. }));
    assert_eq!(a.attempts, 0);
}

#[tokio::test]
async fn calendar_failure_counts_an_attempt() {
    // proves ANC-6.3
    let (r, calendar, _) = rig(ROOT, None, 5);
    r.worker.tick().await.unwrap(); // submits
    calendar.fail_next();
    let report = r.worker.tick().await.unwrap();
    assert_eq!(report.errors.len(), 1);
    let a = anchor(&r).await;
    assert!(matches!(a.state, AnchorState::Pending { .. }));
    assert_eq!(a.attempts, 1);
}

#[tokio::test]
async fn used_up_budget_fails_the_anchor_and_pushes_the_event() {
    // proves ANC-6.3, ANC-11.1
    let (bytes, _) = synthetic(ROOT, HEIGHT);
    let (r, _, id) = rig(ROOT, Some(bytes), 2);
    r.headers.set(HEIGHT, header([0xee; 32]));
    let first = r.worker.tick().await.unwrap();
    assert!(
        !first
            .events
            .iter()
            .any(|e| matches!(e, AnchorEvent::AnchorFailed { .. }))
    );
    let second = r.worker.tick().await.unwrap();
    assert!(
        second
            .events
            .iter()
            .any(|e| matches!(e, AnchorEvent::AnchorFailed { .. }))
    );
    let a = anchor(&r).await;
    assert!(matches!(a.state, AnchorState::Failed { .. }));
    assert_eq!(a.attempts, 2);
    r.worker.tick().await.unwrap();
    assert!(r.outbox.is_acked(id));
}
