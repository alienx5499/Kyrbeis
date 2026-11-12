//! Property 11: adding a proof leaves later entries alone.
// Feature: headers-and-mirror, Property 11
// proves MIR-3.3
use crate::common::{entry, snapshot_dir};
use kyrbeis_anchoring::app::mirror::Mirror;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_mirror::dir::DirMirror;
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_dir_proof.txt",
        ))),
        ..ProptestConfig::default()
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn adding_a_proof_changes_only_that_ots_file(
        gaps in prop::collection::vec(1u64..5, 1..8),
        pick in any::<prop::sample::Index>(),
        proof in prop::collection::vec(any::<u8>(), 1..16),
    ) {
        let mut size = 0u64;
        let entries: Vec<_> = gaps
            .iter()
            .enumerate()
            .map(|(i, g)| {
                size += g;
                entry("books", size, (i % 3) as u8, None)
            })
            .collect();
        let idx = pick.index(entries.len());
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let m = DirMirror::unsynced(dir.path());
        let id = LedgerId::new("books".to_string());
        rt.block_on(async {
            for e in &entries {
                m.publish(e).await.unwrap();
            }
        });
        let before = snapshot_dir(dir.path());
        let mut with_proof = entries[idx].clone();
        with_proof.ots = Some(proof.clone());
        rt.block_on(m.publish(&with_proof)).unwrap();
        let after = snapshot_dir(dir.path());

        let ots_name = format!("books/{}.ots", with_proof.tree_size);
        // Every file other than the target .ots is byte-identical.
        let others = |s: &[(String, Vec<u8>)]| -> Vec<(String, Vec<u8>)> {
            s.iter().filter(|(n, _)| *n != ots_name).cloned().collect()
        };
        prop_assert_eq!(others(&before), others(&after));
        // The target .ots is new, holding exactly the proof.
        prop_assert!(!before.iter().any(|(n, _)| *n == ots_name));
        let got: Vec<_> = after.iter().filter(|(n, _)| *n == ots_name).collect();
        prop_assert_eq!(got.len(), 1);
        prop_assert_eq!(&got[0].1, &proof);

        // Entries read back: only the picked one gained a proof.
        let read = rt.block_on(m.entries(&id)).unwrap();
        let mut expected = entries.clone();
        expected[idx].ots = Some(proof);
        prop_assert_eq!(read, expected);
    }
}
