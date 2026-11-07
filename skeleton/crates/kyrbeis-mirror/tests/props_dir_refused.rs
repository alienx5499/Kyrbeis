//! Property 9: a refused publish leaves every file in the directory byte-identical.
mod common;
use common::{entry, entry_strategy, snapshot_dir};
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_mirror::dir::DirMirror;
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};
use std::sync::atomic::{AtomicUsize, Ordering};

static REFUSALS: AtomicUsize = AtomicUsize::new(0);

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_dir_refused.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
}

/// Publishes each entry; returns how many were refused. Panics if a refusal changed any file.
fn run(entries: &[MirrorEntry]) -> usize {
    let rt = runtime();
    let dir = tempfile::tempdir().unwrap();
    let m = DirMirror::new(dir.path());
    let mut refused = 0;
    for e in entries {
        let before = snapshot_dir(dir.path());
        if rt.block_on(m.publish(e)).is_err() {
            refused += 1;
            assert_eq!(
                before,
                snapshot_dir(dir.path()),
                "refused publish changed files"
            );
        }
    }
    refused
}

// Few ledgers and sizes, many entries: out-of-order and conflicting publishes are common.
fn biased_entry() -> impl Strategy<Value = MirrorEntry> {
    prop_oneof![
        3 => entry_strategy(),
        2 => (1u64..4, 0u8..2, prop::option::of(prop::collection::vec(any::<u8>(), 1..4)))
            .prop_map(|(s, r, o)| entry("a", s, r, o)),
    ]
}

proptest! {
    #![proptest_config(config())]
    // Feature: headers-and-mirror, Property 9
    // proves MIR-2.1
    // proves MIR-3.2
    #[test]
    fn refused_publishes_change_nothing(es in prop::collection::vec(biased_entry(), 1..24)) {
        REFUSALS.fetch_add(run(&es), Ordering::Relaxed);
    }
}

#[test]
fn refusals_do_occur_and_are_checked() {
    // proves MIR-2.1: a smaller tree_size after a larger one is refused.
    // proves MIR-3.2: same tree_size with a different root, and a changed proof, are refused.
    let es = vec![
        entry("a", 5, 1, Some(vec![1, 2])),
        entry("a", 3, 1, None),             // NotAppend
        entry("a", 5, 2, Some(vec![1, 2])), // Conflicting root
        entry("a", 5, 1, Some(vec![9])),    // Conflicting proof change
        entry("a", 5, 1, None),             // Conflicting proof removal
    ];
    assert_eq!(run(&es), 4);
}
