//! Property 7: a digest summarizes the whole journal (JRN-8.1, JRN-8.2).

use crate::common::{Model, TABLES, arb_block, new_tip, to_reals};
use kyrbeis_ledger::MerkleTree;
use kyrbeis_ledger::domain::journal::{Digest, JournalError, LedgerId, LedgerTip, TableName};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, FileFailurePersistence, RngAlgorithm, TestRng, TestRunner};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/journal_digest_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// One step: a block drawn from the seed, or a table creation.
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

/// Issues a digest and checks it against the model, and that the tip did not change.
fn check_digest(tip: &LedgerTip, model: &Model, at: &str) -> Result<Option<Digest>, TestCaseError> {
    let expected_tree = MerkleTree::from_leaves(model.leaves.clone());
    let current_before = tip.current().clone();
    let (seq_before, height_before) = (tip.next_seq(), tip.next_height());
    let result = tip.issue_digest(at);

    // proves JRN-8.2: the tip is equal before and after
    prop_assert_eq!(tip.next_seq(), seq_before);
    prop_assert_eq!(tip.next_height(), height_before);
    prop_assert_eq!(tip.current(), &current_before);
    prop_assert_eq!(tip.tree(), &expected_tree);

    if model.next_seq == 0 {
        // proves JRN-8.2: an empty tip has nothing to digest
        prop_assert!(matches!(result, Err(JournalError::EmptyLedger)));
        return Ok(None);
    }
    // proves JRN-8.1
    let d = result.expect("tip with a revision issues a digest");
    prop_assert_eq!(d.tree_size, model.next_seq);
    prop_assert_eq!(d.tip_seq.0, model.next_seq - 1);
    prop_assert_eq!(Ok(d.root), expected_tree.root_at(d.tree_size));
    prop_assert_eq!(d.issued_at.as_str(), at);
    Ok(Some(d))
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 7: A digest summarizes the whole journal
    // proves JRN-8.1, JRN-8.2
    #[test]
    fn digest_summarizes_the_whole_journal(
        preload in any::<bool>(),
        steps in prop::collection::vec(arb_step(), 0..20),
        at in "[ -~]{0,24}",
    ) {
        let (mut tip, mut model) = if preload {
            (new_tip(), Model::with_tables(&TABLES))
        } else {
            (LedgerTip::new(LedgerId::new(crate::common::LEDGER.to_string())), Model::default())
        };
        let mut issued: Vec<Digest> = Vec::new();
        check_digest(&tip, &model, &at)?;
        for step in steps {
            match step {
                Step::CreateTable(i) => {
                    if tip.create_table(TableName::new(TABLES[i]).expect("valid")).is_ok() {
                        model.tables.push(TABLES[i].to_string());
                    }
                }
                Step::Block(seed) => {
                    let block = draw_block(&model, seed);
                    if tip.commit_block(&to_reals(&block)).is_ok() {
                        model.apply(&block);
                    }
                }
            }
            // a digest between commits matches the model's prefix root
            if let Some(d) = check_digest(&tip, &model, &at)? {
                issued.push(d);
            }
        }
        // proves JRN-8.1: every earlier digest still equals the root of that prefix of the final journal
        let final_tree = MerkleTree::from_leaves(model.leaves.clone());
        for d in &issued {
            prop_assert_eq!(Ok(d.root), final_tree.root_at(d.tree_size));
        }
    }
}
