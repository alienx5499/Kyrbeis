//! Property 5: a passing commit appends exactly its writes.
mod common;

use common::{Model, PlainWrite, TABLES, arb_block, new_tip, to_reals};
use kyrbeis_ledger::MerkleTree;
use kyrbeis_ledger::domain::journal::{BlockHeight, JournalEvent, LedgerTip, RevisionSeq, Version};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, FileFailurePersistence, RngAlgorithm, TestRng, TestRunner};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/journal_commit_props.txt",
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

/// Builds state by committing the first valid block from each seed's draw.
fn build_state(seeds: &[u64]) -> Result<(LedgerTip, Model), TestCaseError> {
    let mut tip = new_tip();
    let mut model = Model::with_tables(&TABLES);
    for seed in seeds {
        let block = draw_block(&model, *seed);
        if model.expected_error(&block).is_none() {
            prop_assert!(tip.commit_block(&to_reals(&block)).is_ok());
            model.apply(&block);
        }
    }
    Ok((tip, model))
}

proptest! {
    #![proptest_config(config())]

    // Feature: journal, Property 5: A passing commit appends exactly its writes
    // proves JRN-4.2, JRN-5.1, JRN-6.1, JRN-6.2, JRN-7.1, JRN-11.2
    #[test]
    fn passing_commit_appends_exactly_its_writes(
        state_seeds in prop::collection::vec(any::<u64>(), 0..10),
        block_seeds in prop::collection::vec(any::<u64>(), 24),
    ) {
        let (mut tip, mut model) = build_state(&state_seeds)?;
        let picked = block_seeds
            .iter()
            .map(|s| draw_block(&model, *s))
            .find(|b| model.expected_error(b).is_none());
        prop_assume!(picked.is_some());
        let block = picked.unwrap_or_default();

        let before_seq = tip.next_seq();
        let before_height = tip.next_height();
        let leaves_before = model.leaves.clone();
        let before_state = model.current.clone();
        let committed = tip.commit_block(&to_reals(&block));
        prop_assert!(committed.is_ok());
        let Ok(committed) = committed else { return Ok(()); };

        // proves JRN-4.2: one record per write, in write order
        prop_assert_eq!(committed.revisions.len(), block.len());
        let n = block.len() as u64;
        // proves JRN-5.1: seqs run first_seq..=last_seq without gaps
        prop_assert_eq!(committed.first_seq, RevisionSeq(before_seq));
        prop_assert_eq!(committed.last_seq, RevisionSeq(before_seq + n - 1));
        prop_assert_eq!(committed.height, BlockHeight(before_height));
        prop_assert_eq!(tip.next_seq(), before_seq + n);
        prop_assert_eq!(tip.next_height(), before_height + 1);

        for (i, (w, r)) in block.iter().zip(&committed.revisions).enumerate() {
            prop_assert_eq!(r.seq, RevisionSeq(before_seq + i as u64));
            prop_assert_eq!(r.table.as_str(), w.table.as_str());
            prop_assert_eq!(r.document_id.as_str(), w.document_id.as_str());
            // proves JRN-6.1, JRN-6.2: first revision is version 0, then previous + 1
            let key = (w.table.clone(), w.document_id.clone());
            let expected_version = before_state.get(&key).map_or(0, |(v, _)| v + 1);
            prop_assert_eq!(r.version, Version(expected_version));
            // proves JRN-7.1: deleted exactly for Deletes
            prop_assert_eq!(r.deleted, w.data.is_none());
        }

        // proves JRN-11.2: BlockCommitted, then one RevisionAppended per record
        prop_assert_eq!(committed.events.len(), committed.revisions.len() + 1);
        prop_assert_eq!(
            &committed.events[0],
            &JournalEvent::BlockCommitted {
                height: committed.height,
                first_seq: committed.first_seq,
                last_seq: committed.last_seq,
            }
        );
        for (ev, r) in committed.events[1..].iter().zip(&committed.revisions) {
            prop_assert_eq!(
                ev,
                &JournalEvent::RevisionAppended {
                    seq: r.seq,
                    table: r.table.clone(),
                    document_id: r.document_id.clone(),
                    version: r.version,
                    leaf_hash: r.leaf_hash,
                }
            );
        }

        // the tree grew by exactly those leaf hashes, in that order
        let added = model.apply(&block);
        let mut expected_leaves = leaves_before;
        expected_leaves.extend(committed.revisions.iter().map(|r| r.leaf_hash));
        prop_assert_eq!(&expected_leaves, &model.leaves);
        prop_assert_eq!(
            added.iter().map(|m| m.leaf_hash).collect::<Vec<_>>(),
            committed.revisions.iter().map(|r| r.leaf_hash).collect::<Vec<_>>()
        );
        prop_assert_eq!(tip.tree().size(), expected_leaves.len() as u64);
        prop_assert_eq!(tip.tree(), &MerkleTree::from_leaves(expected_leaves));
    }
}
