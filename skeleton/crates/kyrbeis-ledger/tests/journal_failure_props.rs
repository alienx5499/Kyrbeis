//! Property 3: a failing commit changes nothing (JRN-4.1, JRN-10.4).
mod common;

use common::{Model, PlainWrite, TABLES, arb_block, new_tip, to_reals};
use kyrbeis_ledger::MerkleTree;
use kyrbeis_ledger::domain::journal::{DocumentId, JournalError, LedgerTip, TableName, Version};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, FileFailurePersistence, RngAlgorithm, TestRng, TestRunner};
use std::collections::{BTreeMap, BTreeSet};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/journal_failure_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// Draws a block for the model's current state, deterministically from `seed`.
fn draw_block(model: &Model, seed: u64) -> Vec<PlainWrite> {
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

/// Plain-field copy of a tip, taken by value (the tree is compared through `Eq`).
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    next_seq: u64,
    next_height: u64,
    tables: BTreeSet<TableName>,
    current: BTreeMap<(TableName, DocumentId), (Version, bool)>,
}

fn snapshot(tip: &LedgerTip) -> Snapshot {
    Snapshot {
        next_seq: tip.next_seq(),
        next_height: tip.next_height(),
        tables: tip.tables().clone(),
        current: tip.current().clone(),
    }
}

/// Tip unchanged and tree equal to a tree built from the model's leaves.
fn assert_unchanged(
    tip: &LedgerTip,
    before: &Snapshot,
    model: &Model,
) -> Result<(), TestCaseError> {
    prop_assert_eq!(&snapshot(tip), before);
    prop_assert_eq!(tip.tree(), &MerkleTree::from_leaves(model.leaves.clone()));
    Ok(())
}

/// Commits valid blocks drawn from the seeds, keeping tip and model in step.
fn build_state(seeds: &[u64]) -> Result<(LedgerTip, Model), TestCaseError> {
    let mut tip = new_tip();
    let mut model = Model::with_tables(&TABLES);
    for &seed in seeds {
        let block = draw_block(&model, seed);
        if model.expected_error(&block).is_none() {
            prop_assert!(tip.commit_block(&to_reals(&block)).is_ok());
            model.apply(&block);
        }
    }
    Ok((tip, model))
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 3: A failing commit changes nothing
    // proves JRN-4.1, JRN-10.4
    #[test]
    fn failing_commit_changes_nothing(
        build in prop::collection::vec(any::<u64>(), 0..6),
        attempts in prop::collection::vec(any::<u64>(), 1..12),
    ) {
        let (mut tip, model) = build_state(&build)?;
        let before = snapshot(&tip);
        let mut failed = 0;
        for seed in attempts {
            let block = draw_block(&model, seed);
            // Only blocks the model says must fail are committed here.
            if model.expected_error(&block).is_none() {
                continue;
            }
            let res = tip.commit_block(&to_reals(&block));
            // proves JRN-10.4: a failing check returns an error
            prop_assert!(res.is_err());
            // proves JRN-4.1: nothing in the tip moved, tree included
            assert_unchanged(&tip, &before, &model)?;
            failed += 1;
        }
        // Too few failing blocks drawn: discard the case instead of passing empty.
        prop_assume!(failed > 0);
    }

    // Feature: journal, Property 3: A failing commit changes nothing (TableExists)
    // proves JRN-4.1, JRN-10.4
    #[test]
    fn table_exists_leaves_tip_unchanged(
        build in prop::collection::vec(any::<u64>(), 0..6),
        pick in 0..TABLES.len(),
    ) {
        let (mut tip, model) = build_state(&build)?;
        let before = snapshot(&tip);
        let res = tip.create_table(TableName::new(TABLES[pick]).expect("valid"));
        prop_assert_eq!(res, Err(JournalError::TableExists));
        assert_unchanged(&tip, &before, &model)?;
    }
}
