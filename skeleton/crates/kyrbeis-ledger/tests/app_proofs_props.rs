//! Property 8: proofs from the handlers verify against the digests (JRN-16.1, JRN-16.2, JRN-18.3).

use crate::app_writes_support::draw_block;
use crate::common::{Model, TABLES, to_reals};
use kyrbeis_ledger::app::{
    CachedLeaves, CommitBlock, CreateLedger, CreateTable, IssueDigest, MemoryClock,
    MemoryDigestStore, MemoryIds, MemoryJournalStore, commit_block, create_ledger, create_table,
    get_digest, issue_digest, prove_consistency, prove_inclusion,
};
use kyrbeis_ledger::domain::journal::DigestId;
use kyrbeis_ledger::domain::merkle::{verify_consistency, verify_inclusion};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/app_proofs_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// One step: commit a block (seed picks it from the model's state) or issue a digest.
#[derive(Debug, Clone)]
enum Step {
    Block(u64),
    Digest,
}

fn arb_step() -> impl Strategy<Value = Step> {
    prop_oneof![
        4 => any::<u64>().prop_map(Step::Block),
        2 => Just(Step::Digest),
    ]
}

/// Runs the steps through the real handlers, then checks every proof.
async fn run(steps: Vec<Step>) -> Result<(), TestCaseError> {
    let store = MemoryJournalStore::default();
    let digests = MemoryDigestStore::default();
    let clock = MemoryClock::default();
    let ids = MemoryIds::default();
    let ledger = create_ledger(
        &store,
        &ids,
        CreateLedger {
            name: crate::common::LEDGER.into(),
        },
    )
    .await
    .expect("ledger");
    for t in TABLES {
        create_table(
            &store,
            CreateTable {
                ledger: ledger.clone(),
                name: t.into(),
            },
        )
        .await
        .expect("table");
    }
    let mut model = Model::with_tables(&TABLES);
    let mut issued: Vec<DigestId> = Vec::new();
    // Tree size of the newest digest; a second digest at the same size is DigestExists.
    let mut digested_at = 0u64;
    for step in steps {
        match step {
            Step::Block(seed) => {
                let block = draw_block(&model, seed);
                let expected = model.expected_error(&block);
                let res = commit_block(
                    &store,
                    CommitBlock {
                        ledger: ledger.clone(),
                        writes: to_reals(&block),
                    },
                )
                .await;
                prop_assert_eq!(res.is_ok(), expected.is_none());
                if res.is_ok() {
                    model.apply(&block);
                }
            }
            Step::Digest => {
                let res = issue_digest(
                    &store,
                    &digests,
                    &clock,
                    &ids,
                    IssueDigest {
                        ledger: ledger.clone(),
                    },
                )
                .await;
                // An empty ledger has no digest (EmptyLedger), nor does a covered size (DigestExists).
                prop_assert_eq!(res.is_ok(), model.next_seq > digested_at);
                if res.is_ok() {
                    digested_at = model.next_seq;
                }
                if let Ok(id) = res {
                    issued.push(id);
                }
            }
        }
    }
    let mut stored = Vec::new();
    for id in &issued {
        stored.push((
            id.clone(),
            get_digest(&digests, &ledger, id).await.expect("get"),
        ));
    }
    // A small cache over the same store answers every proof exactly as the store does.
    let cached = CachedLeaves::new(store.clone(), 2);
    for (id, d) in &stored {
        for seq in 0..d.tree_size {
            prop_assert_eq!(
                prove_inclusion(&cached, &digests, &ledger, seq, id).await,
                prove_inclusion(&store, &digests, &ledger, seq, id).await
            );
        }
        for (new_id, _) in &stored {
            prop_assert_eq!(
                prove_consistency(&cached, &digests, &ledger, id, new_id).await,
                prove_consistency(&store, &digests, &ledger, id, new_id).await
            );
        }
    }
    // proves JRN-16.1, JRN-18.3: each revision below tree_size verifies against that root
    for (id, d) in &stored {
        prop_assert!(d.tree_size <= model.next_seq);
        for seq in 0..d.tree_size {
            let (proof, leaf) = prove_inclusion(&store, &digests, &ledger, seq, id)
                .await
                .expect("inclusion proof");
            prop_assert!(
                verify_inclusion(&leaf, &proof, &d.root),
                "seq {} of {}",
                seq,
                d.tree_size
            );
        }
    }
    // proves JRN-16.2, JRN-18.3: every pair old <= new has a consistency proof
    for (old_id, old) in &stored {
        for (new_id, new) in &stored {
            if old.tree_size > new.tree_size {
                continue;
            }
            let proof = prove_consistency(&store, &digests, &ledger, old_id, new_id)
                .await
                .expect("consistency proof");
            prop_assert!(
                verify_consistency(&old.root, &new.root, &proof),
                "sizes {} -> {}",
                old.tree_size,
                new.tree_size
            );
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 8: Proofs verify against digests
    // proves JRN-16.1, JRN-16.2, JRN-18.3
    #[test]
    fn proofs_verify_against_digests(steps in prop::collection::vec(arb_step(), 1..25)) {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        rt.block_on(run(steps))?;
    }
}
