//! Property 2: counters and versions never skip (JRN-2.2, JRN-3.1, JRN-6.4).

use crate::common::{Model, TABLES, arb_block, new_tip, to_reals};
use kyrbeis_ledger::MerkleTree;
use kyrbeis_ledger::domain::journal::{LedgerTip, RevisionRecord, TableName};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, FileFailurePersistence, RngAlgorithm, TestRng, TestRunner};
use std::collections::BTreeMap;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/journal_counters_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// One step: a block (seed picks it from the model's current state) or a table creation.
#[derive(Debug, Clone)]
enum Step {
    Block(u64),
    CreateTable(usize),
}

fn arb_step() -> impl Strategy<Value = Step> {
    prop_oneof![
        4 => any::<u64>().prop_map(Step::Block),
        1 => (0..TABLES.len()).prop_map(Step::CreateTable),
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

/// Checks the counter and version rules against everything committed so far.
fn check_invariants(
    tip: &LedgerTip,
    model: &Model,
    committed: &[RevisionRecord],
    commits: u64,
) -> Result<(), TestCaseError> {
    // proves JRN-2.2: committed seqs are exactly 0..next_seq-1
    prop_assert_eq!(committed.len() as u64, tip.next_seq());
    for (i, r) in committed.iter().enumerate() {
        prop_assert_eq!(r.seq.0, i as u64);
    }
    prop_assert_eq!(tip.next_seq(), model.next_seq);
    prop_assert_eq!(tip.tree().size(), tip.next_seq());
    prop_assert_eq!(tip.tree(), &MerkleTree::from_leaves(model.leaves.clone()));
    // proves JRN-3.1: next_height is the number of successful commits
    prop_assert_eq!(tip.next_height(), commits);
    prop_assert_eq!(tip.next_height(), model.next_height);
    // proves JRN-6.4: each document's versions run 0, 1, 2, ...
    let mut counts: BTreeMap<(String, String), u64> = BTreeMap::new();
    for r in committed {
        let key = (
            r.table.as_str().to_string(),
            r.document_id.as_str().to_string(),
        );
        let n = counts.entry(key).or_insert(0);
        prop_assert_eq!(r.version.0, *n);
        *n += 1;
    }
    for ((t, d), (v, _)) in tip.current() {
        let n = counts.get(&(t.as_str().to_string(), d.as_str().to_string()));
        prop_assert_eq!(n.map(|n| n - 1), Some(v.0));
    }
    Ok(())
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 2: Counters and versions never skip
    // proves JRN-2.2, JRN-3.1, JRN-6.4
    #[test]
    fn counters_and_versions_never_skip(
        preload in any::<bool>(),
        steps in prop::collection::vec(arb_step(), 1..25),
    ) {
        let (mut tip, mut model) = if preload {
            (new_tip(), Model::with_tables(&TABLES))
        } else {
            (LedgerTip::new(kyrbeis_ledger::domain::journal::LedgerId::new(crate::common::LEDGER.to_string())), Model::default())
        };
        let mut committed: Vec<RevisionRecord> = Vec::new();
        let mut commits = 0u64;
        for step in steps {
            match step {
                Step::CreateTable(i) => {
                    let name = TABLES[i];
                    let res = tip.create_table(TableName::new(name).expect("valid"));
                    prop_assert_eq!(res.is_ok(), !model.tables.iter().any(|t| t == name));
                    if res.is_ok() {
                        model.tables.push(name.to_string());
                    }
                }
                Step::Block(seed) => {
                    let block = draw_block(&model, seed);
                    let expected = model.expected_error(&block);
                    match tip.commit_block(&to_reals(&block)) {
                        Ok(b) => {
                            prop_assert!(expected.is_none());
                            model.apply(&block);
                            commits += 1;
                            committed.extend(b.revisions);
                        }
                        Err(_) => prop_assert!(expected.is_some()),
                    }
                }
            }
            check_invariants(&tip, &model, &committed, commits)?;
        }
    }
}
