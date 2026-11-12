//! Property 4: the first failing check is the reported one
//! (JRN-6.3, JRN-7.2 to JRN-7.4, JRN-10.1, JRN-10.2, JRN-10.3, JRN-10.5).

use crate::common::{
    Model, ModelError, PlainWrite, TABLES, arb_block, has_float, new_tip, to_reals,
};
use kyrbeis_hash::HashError;
use kyrbeis_ledger::domain::journal::JournalError;
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, FileFailurePersistence, RngAlgorithm, TestRng, TestRunner};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/journal_order_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

/// One step: a block drawn from the model state; `single` keeps only its first write.
#[derive(Debug, Clone)]
struct Step {
    seed: u64,
    single: bool,
}

fn arb_step() -> impl Strategy<Value = Step> {
    (any::<u64>(), prop::bool::weighted(0.4)).prop_map(|(seed, single)| Step { seed, single })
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

fn to_journal_error(e: ModelError) -> JournalError {
    match e {
        ModelError::EmptyBlock => JournalError::EmptyBlock,
        ModelError::DuplicateDocumentInBlock => JournalError::DuplicateDocumentInBlock,
        ModelError::UnknownTable => JournalError::UnknownTable,
        ModelError::WriteAfterDelete => JournalError::WriteAfterDelete,
        ModelError::DeleteMissing => JournalError::DeleteMissing,
        ModelError::VersionConflict => JournalError::VersionConflict,
        ModelError::FloatData => JournalError::Hash(HashError::FloatNotAllowed),
    }
}

/// The delete and version rules, written out directly for one write to a known
/// table with no float data (JRN-6.3, JRN-7.2 to JRN-7.4).
fn single_write_rule(model: &Model, w: &PlainWrite) -> Option<JournalError> {
    let state = model.current.get(&(w.table.clone(), w.document_id.clone()));
    match state {
        Some((_, true)) => Some(JournalError::WriteAfterDelete), // JRN-7.2
        None if w.data.is_none() => Some(JournalError::DeleteMissing), // JRN-7.3
        None if w.expected_version.is_some() => Some(JournalError::VersionConflict),
        Some((v, false)) if w.expected_version != Some(*v) => Some(JournalError::VersionConflict), // JRN-6.3, JRN-7.4
        Some(_) | None => None,
    }
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 4: The first failing check is the reported one
    // proves JRN-6.3, JRN-7.2, JRN-7.3, JRN-7.4, JRN-10.1, JRN-10.2, JRN-10.3, JRN-10.5
    #[test]
    fn first_failing_check_is_reported(
        steps in prop::collection::vec(arb_step(), 1..25),
    ) {
        let mut tip = new_tip();
        let mut model = Model::with_tables(&TABLES);
        for step in steps {
            let mut block = draw_block(&model, step.seed);
            if step.single {
                block.truncate(1);
            }
            let expected = model.expected_error(&block).map(to_journal_error);
            let result = tip.commit_block(&to_reals(&block));
            // proves JRN-10.5: the error is the model's first failure
            match (&result, &expected) {
                (Ok(_), None) => {}
                (Err(got), Some(want)) => prop_assert_eq!(got, want),
                (got, want) => prop_assert!(false, "got {:?}, model expects {:?}", got.as_ref().err(), want),
            }
            // proves JRN-6.3, JRN-7.2, JRN-7.3, JRN-7.4: delete and version rules
            if let [w] = block.as_slice() {
                let known = model.tables.contains(&w.table);
                if known && !w.data.as_ref().is_some_and(has_float) {
                    prop_assert_eq!(result.as_ref().err().cloned(), single_write_rule(&model, w));
                }
            }
            // proves JRN-10.1, JRN-10.2, JRN-10.3: structural checks come first
            if block.is_empty() {
                prop_assert_eq!(result.as_ref().err(), Some(&JournalError::EmptyBlock));
            }
            if result.is_ok() {
                model.apply(&block);
            }
        }
    }
}
