//! Property 6: leaf hashes follow the preimage rules (JRN-9.1, JRN-9.2, JRN-9.3, JRN-18.4).

use crate::common::{Model, PlainWrite, TABLES, arb_block, arb_float_data, new_tip, to_reals};
use kyrbeis_hash::{HashError, canonical_preimage, leaf_hash};
use kyrbeis_ledger::domain::journal::JournalError;
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, FileFailurePersistence, RngAlgorithm, TestRng, TestRunner};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/journal_leaf_props.txt",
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

/// Commits blocks drawn from `seeds`; every block that the model accepts must also commit.
/// Returns the tip, the model, and each committed block with the writes behind it.
type Committed = Vec<(
    Vec<PlainWrite>,
    kyrbeis_ledger::domain::journal::CommittedBlock,
)>;

fn commit_all(
    seeds: &[u64],
) -> Result<(kyrbeis_ledger::domain::journal::LedgerTip, Model, Committed), TestCaseError> {
    let mut tip = new_tip();
    let mut model = Model::with_tables(&TABLES);
    let mut done = Vec::new();
    for &seed in seeds {
        let block = draw_block(&model, seed);
        if model.expected_error(&block).is_some() {
            continue;
        }
        let committed = tip.commit_block(&to_reals(&block));
        prop_assert!(
            committed.is_ok(),
            "model accepted the block, tip refused: {committed:?}"
        );
        let committed = committed.expect("checked above");
        model.apply(&block);
        done.push((block, committed));
    }
    Ok((tip, model, done))
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 6: Leaf hashes follow the preimage rules
    // proves JRN-9.1, JRN-9.2, JRN-18.4
    #[test]
    fn leaf_hashes_follow_preimage_rules(
        seeds in prop::collection::vec(any::<u64>(), 1..8),
    ) {
        let (_, _, done) = commit_all(&seeds)?;
        // The test rebuilds the preimage with its own model, advancing it block by block.
        let mut model = Model::with_tables(&TABLES);
        for (block, committed) in &done {
            prop_assert_eq!(committed.revisions.len(), block.len());
            let height = model.next_height;
            for (w, rec) in block.iter().zip(&committed.revisions) {
                let key = (w.table.clone(), w.document_id.clone());
                let version = model.current.get(&key).map_or(0, |(v, _)| v + 1);
                let input = model.preimage(w, rec.seq.0, height, version);
                let expected = canonical_preimage(&input).expect("valid block has no floats");
                // proves JRN-9.1: bytes equal the preimage the test builds itself
                prop_assert_eq!(&rec.canonical_bytes, &expected);
                // proves JRN-9.2: leaf hash is the kernel leaf hash of those bytes
                prop_assert_eq!(rec.leaf_hash, leaf_hash(&rec.canonical_bytes));
                prop_assert_eq!(rec.leaf_hash, leaf_hash(&expected));
                prop_assert_eq!(rec.deleted, w.data.is_none());
            }
            model.apply(block);
        }
    }

    // Feature: journal, Property 6: the deleted flag does not affect the bytes
    // proves JRN-9.1, JRN-9.2
    #[test]
    fn deleted_flag_does_not_affect_bytes(
        seeds in prop::collection::vec(any::<u64>(), 1..8),
    ) {
        let (_, _, done) = commit_all(&seeds)?;
        for (_, committed) in &done {
            for rec in &committed.revisions {
                // Flipping `deleted` on a copy leaves bytes and leaf hash as they were,
                // and both still match what the kernel computes from the bytes.
                let mut flipped = rec.clone();
                flipped.deleted = !flipped.deleted;
                prop_assert_eq!(&flipped.canonical_bytes, &rec.canonical_bytes);
                prop_assert_eq!(flipped.leaf_hash, leaf_hash(&rec.canonical_bytes));
                // The delete/put difference lives in the preimage `op`, not in the flag:
                // the stored bytes carry the op the flag reports.
                let text = String::from_utf8(rec.canonical_bytes.clone()).expect("utf-8 JSON");
                let op = if rec.deleted { "\"op\":\"delete\"" } else { "\"op\":\"put\"" };
                prop_assert!(text.contains(op), "bytes {text} lack {op}");
            }
        }
    }

    // Feature: journal, Property 6: float data is refused
    // proves JRN-9.3
    #[test]
    fn float_data_is_refused(
        seeds in prop::collection::vec(any::<u64>(), 0..5),
        seed in any::<u64>(),
        pick in any::<prop::sample::Index>(),
        float in arb_float_data(),
    ) {
        let (mut tip, model, _) = commit_all(&seeds)?;
        // A prefix the model accepts (or none), then a Put with float data on a fresh
        // document, so the float is the only fault in the block.
        let mut block = draw_block(&model, seed);
        if model.expected_error(&block).is_some() {
            block.clear();
        }
        let float_write = PlainWrite {
            table: TABLES[pick.index(TABLES.len())].to_string(),
            document_id: "01920000-0000-7000-8000-000000000009".to_string(),
            expected_version: None,
            data: Some(float),
            actor: "tester".to_string(),
            reason: None,
            at: "2026-11-01T00:00:00Z".to_string(),
        };
        block.insert(pick.index(block.len() + 1), float_write);
        prop_assert!(model.expected_error(&block) == Some(crate::common::ModelError::FloatData));
        let before_seq = tip.next_seq();
        let before_height = tip.next_height();
        let result = tip.commit_block(&to_reals(&block));
        prop_assert_eq!(result.err(), Some(JournalError::Hash(HashError::FloatNotAllowed)));
        // A refused write leaves the tip as it was (JRN-4.1).
        prop_assert_eq!(tip.next_seq(), before_seq);
        prop_assert_eq!(tip.next_height(), before_height);
    }
}
