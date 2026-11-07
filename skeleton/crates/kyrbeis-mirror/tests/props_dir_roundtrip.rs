//! Property 10: round trip through the directory.
// Feature: headers-and-mirror, Property 10
mod common;
use common::entry;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_mirror::dir::DirMirror;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// One ledger's entries: strictly increasing tree_size, each with a root and optional proof.
fn ledger_entries(name: &'static str) -> impl Strategy<Value = Vec<MirrorEntry>> {
    prop::collection::btree_map(
        1u64..1000,
        (
            any::<u8>(),
            prop::option::of(prop::collection::vec(any::<u8>(), 1..16)),
        ),
        0..8,
    )
    .prop_map(move |m| {
        m.into_iter()
            .map(|(size, (root, ots))| entry(name, size, root, ots))
            .collect()
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_dir_roundtrip.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves MIR-4.4
    #[test]
    fn publish_all_then_entries_returns_equal_entries(
        a in ledger_entries("a"),
        b in ledger_entries("b"),
        c in ledger_entries("c"),
    ) {
        let dir = tempfile::tempdir().unwrap();
        let mirror = DirMirror::new(dir.path());
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(async {
            // Interleave ledgers: round-robin by position.
            let ledgers = [&a, &b, &c];
            let longest = ledgers.iter().map(|l| l.len()).max().unwrap_or(0);
            for i in 0..longest {
                for l in &ledgers {
                    if let Some(e) = l.get(i) {
                        mirror.publish(e).await.unwrap();
                    }
                }
            }
            for (name, expected) in [("a", &a), ("b", &b), ("c", &c)] {
                let got = mirror.entries(&LedgerId::new(name.to_string())).await.unwrap();
                prop_assert_eq!(&got, expected);
                for (g, e) in got.iter().zip(expected.iter()) {
                    prop_assert_eq!(g.ots.is_some(), e.ots.is_some());
                }
            }
            Ok(())
        })?;
    }
}
