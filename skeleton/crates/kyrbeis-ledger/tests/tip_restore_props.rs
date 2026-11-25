//! A tip restored from leaf hashes and each document's latest state alone behaves
//! exactly like the tip that committed every block itself, and its digest root is
//! the root of the full leaf tree, at every size including those around powers of two.

use crate::app_writes_support::draw_block;
use crate::common::{Model, PlainWrite, TABLES, new_tip, to_reals};
use kyrbeis_ledger::domain::journal::{DocumentId, LedgerTip, RevisionRecord, TableName, Version};
use kyrbeis_ledger::{Hash, MerkleTree};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use serde_json::json;
use std::collections::BTreeMap;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 128,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/tip_restore_props.txt",
        ))),
        ..ProptestConfig::default()
    }
}

type Latest = BTreeMap<(TableName, DocumentId), (Version, bool)>;

/// The full replay: every leaf hash in seq order, and the last record of each document.
fn replay(records: &[RevisionRecord]) -> (Vec<Hash>, Latest) {
    let mut latest = BTreeMap::new();
    for r in records {
        latest.insert(
            (r.table.clone(), r.document_id.clone()),
            (r.version, r.deleted),
        );
    }
    (records.iter().map(|r| r.leaf_hash).collect(), latest)
}

fn restored(live: &LedgerTip, records: &[RevisionRecord]) -> LedgerTip {
    let (leaves, latest) = replay(records);
    LedgerTip::restore(
        live.id().clone(),
        live.tables().clone(),
        leaves,
        latest,
        live.next_height(),
    )
}

/// Restores from `records`, checks counters and the digest against the full tree,
/// then commits `next` on both tips: output bytes, errors and tips must match.
fn step(
    live: &mut LedgerTip,
    records: &mut Vec<RevisionRecord>,
    next: &[PlainWrite],
) -> Result<bool, TestCaseError> {
    let mut tip = restored(live, records);
    prop_assert_eq!(&tip, &*live);
    prop_assert_eq!(tip.next_seq(), records.len() as u64);
    let digest = tip.issue_digest("t");
    prop_assert_eq!(&digest, &live.issue_digest("t"));
    if let Ok(d) = digest {
        let (leaves, _) = replay(records);
        prop_assert_eq!(
            Ok(d.root),
            MerkleTree::from_leaves(leaves).root_at(d.tree_size)
        );
    }
    let writes = to_reals(next);
    let got = tip.commit_block(&writes);
    let want = live.commit_block(&writes);
    prop_assert_eq!(&got, &want);
    prop_assert_eq!(&tip, &*live);
    let ok = want.is_ok();
    if let Ok(b) = want {
        records.extend(b.revisions);
    }
    Ok(ok)
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn restored_tip_matches_live_tip(seeds in prop::collection::vec(any::<u64>(), 1..40)) {
        let (mut live, mut model) = (new_tip(), Model::with_tables(&TABLES));
        let mut records: Vec<RevisionRecord> = Vec::new();
        for seed in seeds {
            let block = draw_block(&model, seed);
            let expected = model.expected_error(&block);
            let ok = step(&mut live, &mut records, &block)?;
            prop_assert_eq!(ok, expected.is_none());
            model.apply(&block);
        }
        step(&mut live, &mut records, &[])?;
    }
}

/// 37 documents in turn, replaced by a fresh 37 every 370 writes so deletes never stall growth.
fn doc(i: u64) -> String {
    format!("01920000-0000-7000-8000-{:012x}", i % 37 + 37 * (i / 370))
}

/// One write per block over 37 documents in turn: puts, updates, deletes, stale
/// versions and writes after delete, so every error kind meets every tree size.
fn write_for(model: &Model, i: u64) -> PlainWrite {
    let document_id = doc(i);
    let state = model
        .current
        .get(&(TABLES[0].to_string(), document_id.clone()))
        .copied();
    let expected_version = match (i % 11, state) {
        (5, Some((v, _))) => Some(v + 3),
        (_, Some((v, _))) => Some(v),
        (_, None) => None,
    };
    PlainWrite {
        table: TABLES[0].to_string(),
        document_id,
        expected_version,
        data: (i % 13 != 7).then(|| json!({ "n": i })),
        actor: "a".to_string(),
        reason: None,
        at: "2026-11-01T00:00:00Z".to_string(),
    }
}

#[test]
fn restored_tip_matches_live_tip_at_every_size_to_1030() {
    let (mut live, mut model) = (new_tip(), Model::with_tables(&TABLES));
    let mut records: Vec<RevisionRecord> = Vec::new();
    let mut i = 0u64;
    let mut failures = 0u64;
    while records.len() < 1030 {
        assert!(i < 10_000, "the sweep must keep growing");
        let block = vec![write_for(&model, i)];
        if !step(&mut live, &mut records, &block).expect("restore matches") {
            failures += 1;
        }
        model.apply(&block);
        i += 1;
    }
    step(&mut live, &mut records, &[]).expect("restore matches");
    assert!(failures > 0, "the sweep must also cover rejected blocks");
}
