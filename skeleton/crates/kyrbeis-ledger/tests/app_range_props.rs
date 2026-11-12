//! Property 9: out-of-range proofs are refused (JRN-16.3).

use crate::common::{Model, TABLES, arb_block, to_reals};
use kyrbeis_ledger::app::{
    AppError, CommitBlock, CreateLedger, CreateTable, IssueDigest, MemoryClock, MemoryDigestStore,
    MemoryIds, MemoryJournalStore, commit_block, create_ledger, create_table, get_digest,
    issue_digest, prove_consistency, prove_inclusion,
};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, FileFailurePersistence, RngAlgorithm, TestRng, TestRunner};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/app_range_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// One step: commit a block drawn from `seed`, or take a digest.
#[derive(Debug, Clone)]
enum Step {
    Block(u64),
    Digest,
}

fn arb_step() -> impl Strategy<Value = Step> {
    prop_oneof![
        3 => any::<u64>().prop_map(Step::Block),
        2 => Just(Step::Digest),
    ]
}

/// Draws a block for the model's current state, deterministically from `seed`.
fn draw_block(model: &Model, seed: u64) -> Vec<crate::common::PlainWrite> {
    let mut bytes = [0u8; 32];
    for chunk in bytes.chunks_mut(8) {
        chunk.copy_from_slice(&seed.to_le_bytes());
    }
    let rng = TestRng::from_seed(RngAlgorithm::ChaCha, &bytes);
    let mut runner = TestRunner::new_with_rng(Config::default(), rng);
    arb_block(model)
        .new_tree(&mut runner)
        .expect("strategy never rejects")
        .current()
}

struct World {
    store: MemoryJournalStore,
    digests: MemoryDigestStore,
    clock: MemoryClock,
    ids: MemoryIds,
}

fn world() -> World {
    World {
        store: MemoryJournalStore::default(),
        digests: MemoryDigestStore::default(),
        clock: MemoryClock::default(),
        ids: MemoryIds::default(),
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
}

/// Runs the steps through the real handlers; returns the ledger and every digest
/// taken, with its tree size, in the order taken (sizes can differ between digests).
async fn run_steps(
    w: &World,
    steps: &[Step],
) -> Result<(LedgerId, Vec<(DigestId, u64)>), TestCaseError> {
    let ledger = create_ledger(
        &w.store,
        &w.ids,
        CreateLedger {
            name: crate::common::LEDGER.into(),
        },
    )
    .await
    .expect("ledger");
    for t in TABLES {
        create_table(
            &w.store,
            CreateTable {
                ledger: ledger.clone(),
                name: t.into(),
            },
        )
        .await
        .expect("table");
    }
    let mut model = Model::with_tables(&TABLES);
    let mut taken: Vec<(DigestId, u64)> = Vec::new();
    let mut steps = steps.to_vec();
    steps.push(Step::Digest);
    for step in steps {
        match step {
            Step::Block(seed) => {
                let block = draw_block(&model, seed);
                if model.expected_error(&block).is_none() {
                    let writes = to_reals(&block);
                    commit_block(
                        &w.store,
                        CommitBlock {
                            ledger: ledger.clone(),
                            writes,
                        },
                    )
                    .await
                    .expect("model says the block is valid");
                    model.apply(&block);
                }
            }
            Step::Digest => {
                let cmd = IssueDigest {
                    ledger: ledger.clone(),
                };
                // An empty ledger may refuse a digest; only issued digests are recorded.
                if let Ok(id) = issue_digest(&w.store, &w.digests, &w.clock, &w.ids, cmd).await {
                    let d = get_digest(&w.digests, &ledger, &id).await.expect("get");
                    prop_assert_eq!(d.tree_size, model.next_seq);
                    taken.push((id, d.tree_size));
                }
            }
        }
    }
    Ok((ledger, taken))
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 9: Out-of-range proofs are refused
    // proves JRN-16.3
    #[test]
    fn inclusion_beyond_tree_size_is_out_of_range(
        steps in prop::collection::vec(arb_step(), 1..16),
        offsets in prop::collection::vec(0u64..64, 1..6),
        use_max in any::<bool>(),
    ) {
        let rt = runtime();
        let w = world();
        rt.block_on(async {
            let (ledger, taken) = run_steps(&w, &steps).await?;
            for (id, size) in &taken {
                // proves JRN-16.3: seq == tree_size, above it, and u64::MAX are refused
                let mut seqs: Vec<u64> = offsets.iter().map(|o| size + o).collect();
                if use_max {
                    seqs.push(u64::MAX);
                }
                for seq in seqs {
                    let r = prove_inclusion(&w.store, &w.digests, &ledger, seq, id).await;
                    prop_assert_eq!(r.err(), Some(AppError::ProofOutOfRange));
                }
                // a seq inside the digest still succeeds, even after later commits
                if *size > 0 {
                    let ok = prove_inclusion(&w.store, &w.digests, &ledger, size - 1, id).await;
                    prop_assert!(ok.is_ok());
                }
            }
            Ok(())
        })?;
    }

    // Feature: journal, Property 9: Out-of-range proofs are refused
    // proves JRN-16.3
    #[test]
    fn consistency_with_old_above_new_is_out_of_range(
        steps in prop::collection::vec(arb_step(), 1..16),
    ) {
        let rt = runtime();
        let w = world();
        rt.block_on(async {
            let (ledger, taken) = run_steps(&w, &steps).await?;
            for (old, old_size) in &taken {
                for (new, new_size) in &taken {
                    let r = prove_consistency(&w.store, &w.digests, &ledger, old, new).await;
                    if old_size > new_size {
                        // proves JRN-16.3: old tree_size above new tree_size is refused
                        prop_assert_eq!(r.err(), Some(AppError::ProofOutOfRange));
                    } else {
                        prop_assert!(r.is_ok());
                    }
                }
            }
            Ok(())
        })?;
    }
}
