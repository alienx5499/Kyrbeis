//! Property 10: duplicate delivery is idempotent.
use kyrbeis_anchoring::app::config::WorkerConfig;
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::memory::clock::ManualClock;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::memory::outbox::MemoryAnchorOutbox;
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::RetryBudget;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use kyrbeis_ots::proof::Receipt;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use std::collections::BTreeSet;

// 2026-01-01T00:00:00Z
const NOW: u64 = 1_767_225_600;
const IDS: u8 = 6;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_idempotent.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn ledger() -> LedgerId {
    LedgerId::new("acme".to_string())
}
fn did(n: u8) -> DigestId {
    DigestId::new(format!("d-{n}"))
}
/// The digest for id `n` is fixed, so a repeat is the same delivery again.
fn digest(n: u8) -> Digest {
    Digest {
        tip_seq: RevisionSeq(u64::from(n) + 1),
        tree_size: u64::from(n) + 1,
        root: [n; 32],
        issued_at: "2026-01-01T00:00:00Z".to_string(),
    }
}

/// Runs `ticks` ticks over the delivered ids; returns every stored anchor by id.
async fn run(deliveries: &[u8], ticks: usize) -> Vec<Option<Anchor>> {
    let (store, outbox) = (MemoryAnchorStore::new(), MemoryAnchorOutbox::new());
    for &n in deliveries {
        outbox.push(&ledger(), &did(n), &digest(n));
    }
    let worker = AnchorWorker::new(
        store.clone(),
        outbox,
        // A calendar that answers: with a failing one every extra tick counts
        // another attempt, which is retry behaviour, not duplicate delivery.
        MemoryCalendar::new(
            vec![Receipt {
                calendar: "https://cal.example".to_string(),
                bytes: vec![1, 2, 3],
            }],
            None,
        ),
        MemoryHeaders::new(),
        ManualClock::new(NOW),
        WorkerConfig {
            budget: RetryBudget {
                max_attempts: 3,
                max_age_secs: 100,
            },
            // Large enough to see every delivery: unacknowledged events stay in the window.
            poll_limit: 16,
        },
    );
    for _ in 0..ticks {
        worker.tick().await.unwrap();
    }
    snapshot(&store).await
}

async fn snapshot(store: &MemoryAnchorStore) -> Vec<Option<Anchor>> {
    let mut all = Vec::new();
    for n in 0..IDS {
        all.push(store.get(&did(n)).await.unwrap());
    }
    all
}

fn dedup(list: &[u8]) -> Vec<u8> {
    let mut seen = BTreeSet::new();
    list.iter().copied().filter(|n| seen.insert(*n)).collect()
}

proptest! {
    #![proptest_config(config())]

    // Feature: anchoring, Property 10: Duplicate delivery is idempotent
    // proves ANC-11.2
    #[test]
    fn duplicate_delivery_is_idempotent(
        list in prop::collection::vec(0..IDS, 0..12),
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        // Enough ticks to drain the poll window for every delivery.
        let ticks = list.len() + 2;
        let unique = dedup(&list);
        let (with_dups, without, after_more) = rt.block_on(async {
            let a = run(&list, ticks).await;
            let b = run(&unique, ticks).await;
            let c = run(&list, ticks + 3).await;
            (a, b, c)
        });
        // One anchor per distinct digest id, none for ids never delivered.
        for n in 0..IDS {
            prop_assert_eq!(with_dups[usize::from(n)].is_some(), unique.contains(&n));
            if let Some(a) = &with_dups[usize::from(n)] {
                prop_assert_eq!(&a.digest_id, &did(n));
                prop_assert_eq!(a.root, [n; 32]);
            }
        }
        // Duplicates leave the store exactly as the de-duplicated run does.
        prop_assert_eq!(&with_dups, &without);
        // Further ticks (repeated delivery) change nothing.
        prop_assert_eq!(&with_dups, &after_more);
    }
}
