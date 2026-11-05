//! Submission gap across ledgers and clock advances.
use kyrbeis_anchoring::app::config::{SUBMISSION_GAP_SECS, WorkerConfig};
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::memory::clock::ManualClock;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::memory::outbox::MemoryAnchorOutbox;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::state::{AnchorState, RetryBudget};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use kyrbeis_ots::proof::Receipt;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

const NOW: u64 = 1_767_225_600;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_gap.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// One step of a schedule: push a digest to a ledger, or advance the clock
/// and tick.
#[derive(Debug, Clone)]
enum Step {
    Push(u8),
    Advance(u64),
}
fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        3 => (0u8..3).prop_map(Step::Push),
        2 => prop_oneof![Just(0u64), 1..SUBMISSION_GAP_SECS, Just(SUBMISSION_GAP_SECS),
            SUBMISSION_GAP_SECS..3 * SUBMISSION_GAP_SECS].prop_map(Step::Advance),
    ]
}

proptest! {
    #![proptest_config(config())]

    // proves ANC-7.1, ANC-7.2, ANC-7.3
    // Feature: anchoring, Property 9: Submission gap
    #[test]
    fn each_ledger_submits_at_most_once_per_gap_and_oldest_first(
        steps in prop::collection::vec(step(), 1..30),
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        rt.block_on(async {
            let (store, outbox) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
            let clock = ManualClock::new(NOW);
            let calendar = MemoryCalendar::new(
                vec![Receipt { calendar: "c".to_string(), bytes: vec![1] }], None);
            let config = WorkerConfig {
                budget: RetryBudget { max_attempts: 5, max_age_secs: 0 },
                poll_limit: 1000,
            };
            let worker = AnchorWorker::new(
                store.clone(), outbox.clone(), calendar, MemoryHeaders::new(),
                clock.clone(), config);
            // Per ledger: digest ids in push order, and submission times seen.
            let mut pushed: Vec<Vec<String>> = vec![vec![]; 3];
            let mut submitted: Vec<Vec<(u64, String)>> = vec![vec![]; 3];
            let mut n = 0u32;
            for s in steps {
                match s {
                    Step::Push(l) => {
                        n += 1;
                        let id = format!("d-{n}");
                        let d = Digest { tip_seq: RevisionSeq(u64::from(n)),
                            tree_size: u64::from(n), root: [n as u8; 32],
                            issued_at: "2026-01-01T00:00:00Z".to_string() };
                        outbox.push(&LedgerId::new(format!("l{l}")), &DigestId::new(id.clone()), &d);
                        pushed[l as usize].push(id);
                    }
                    Step::Advance(secs) => {
                        clock.advance(secs);
                        worker.tick().await.unwrap();
                        for l in 0..3 {
                            for id in &pushed[l] {
                                let a = store.get(&DigestId::new(id.clone())).await.unwrap();
                                let Some(a) = a else { continue };
                                if let (AnchorState::Pending { .. }, Some(t)) = (&a.state, a.submitted_at)
                                    && !submitted[l].iter().any(|(_, i)| i == id)
                                {
                                    submitted[l].push((t, id.clone()));
                                }
                            }
                        }
                    }
                }
            }
            for l in 0..3 {
                let times = &submitted[l];
                // At most one submission per gap window.
                for w in times.windows(2) {
                    prop_assert!(w[1].0 >= w[0].0 + SUBMISSION_GAP_SECS);
                }
                // Always the oldest: submissions follow push order, no gaps in it.
                for (k, (_, id)) in times.iter().enumerate() {
                    prop_assert_eq!(id, &pushed[l][k]);
                }
            }
            Ok(())
        })?;
    }
}
