//! A failed attempt names its digest, the step that failed and the error kind,
//! so the runner can log one line per failure and a pass summary.
use kyrbeis_anchoring::app::config::WorkerConfig;
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::memory::clock::ManualClock;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::memory::outbox::MemoryAnchorOutbox;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_anchoring::app::report::{AttemptFailure, TickReport};
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::state::{BlockHeader, RetryBudget};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use kyrbeis_ots::proof::{Attestation, Node, Proof, Receipt};

const ROOT: [u8; 32] = [4u8; 32];
const HEIGHT: u64 = 800_000;

/// A header port whose second source answered with HTTP 429.
struct RateLimited;

impl BitcoinHeaders for RateLimited {
    async fn header(&self, _height: u64) -> Result<Option<BlockHeader>, AnchoringError> {
        Err(AnchoringError::HeaderSource {
            source: "B",
            kind: "header source status 429".to_string(),
        })
    }
}

fn proof() -> Vec<u8> {
    kyrbeis_ots::serialize::serialize(&Proof {
        digest: ROOT,
        tree: Node::Attest(Attestation::Bitcoin { height: HEIGHT }),
    })
}

/// Two ticks: the first submits and asks at once, the second asks again, after
/// breaking the calendar if asked.
async fn two_ticks<H: BitcoinHeaders>(
    upgrade: Option<Vec<u8>>,
    headers: H,
    break_calendar: bool,
) -> (TickReport, TickReport) {
    let outbox = MemoryAnchorOutbox::new();
    let calendar = MemoryCalendar::new(
        vec![Receipt {
            calendar: "https://cal.example".to_string(),
            bytes: vec![1, 2, 3],
        }],
        upgrade,
    );
    outbox.push(
        &LedgerId::new("a".to_string()),
        &DigestId::new("d-1".to_string()),
        &Digest {
            tip_seq: RevisionSeq(1),
            tree_size: 1,
            root: ROOT,
            issued_at: "2026-01-01T00:00:00Z".to_string(),
        },
    );
    let config = WorkerConfig {
        budget: RetryBudget {
            max_attempts: 5,
            max_age_secs: 86_400,
        },
        poll_limit: 50,
    };
    let w = AnchorWorker::new(
        MemoryAnchorStore::new(),
        outbox,
        calendar.clone(),
        headers,
        ManualClock::new(1_767_225_600),
        config,
    );
    let first = w.tick().await.unwrap();
    if break_calendar {
        calendar.fail_next();
    }
    (first, w.tick().await.unwrap())
}

fn failure(step: &str, kind: &str) -> AttemptFailure {
    AttemptFailure {
        digest_id: DigestId::new("d-1".to_string()),
        step: step.to_string(),
        kind: kind.to_string(),
    }
}

#[tokio::test]
async fn calendar_upgrade_failure_names_digest_step_and_kind() {
    let (first, report) = two_ticks(None, MemoryHeaders::new(), true).await;
    assert!(first.failures.is_empty(), "{:?}", first.failures);
    assert_eq!(
        report.failures,
        vec![failure("calendar upgrade", "ots: calendar error")]
    );
    assert_eq!(
        report.failures[0].to_string(),
        "anchor attempt failed: digest=d-1 step=calendar upgrade error=ots: calendar error"
    );
}

#[tokio::test]
async fn header_source_failure_names_the_source_and_status() {
    let (report, _) = two_ticks(Some(proof()), RateLimited, false).await;
    assert_eq!(
        report.failures,
        vec![failure("header source B", "header source status 429")]
    );
}

#[tokio::test]
async fn absent_header_is_a_verify_failure() {
    let (report, _) = two_ticks(Some(proof()), MemoryHeaders::new(), false).await;
    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.failures[0].step, "verify");
}

#[tokio::test]
async fn pass_summary_counts_submitted_confirmed_and_failed() {
    let headers = MemoryHeaders::new();
    headers.set(
        HEIGHT,
        BlockHeader {
            merkle_root: ROOT,
            block_hash: [7u8; 32],
        },
    );
    let (confirmed, _) = two_ticks(Some(proof()), headers, false).await;
    assert_eq!(
        confirmed.summary(),
        "anchor pass: submitted 1, confirmed 1, failed 0"
    );
    let (_, failed) = two_ticks(None, MemoryHeaders::new(), true).await;
    assert_eq!(
        failed.summary(),
        "anchor pass: submitted 0, confirmed 0, failed 1"
    );
}
