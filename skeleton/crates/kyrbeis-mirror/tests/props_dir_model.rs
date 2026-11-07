//! Property 8: after every publish step each ledger is strictly increasing by
//! `tree_size`, and DirMirror and MemoryMirror agree with a Vec model.
mod common;

use common::{apply, entry_strategy, snapshot_dir};
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_mirror::dir::DirMirror;
use kyrbeis_mirror::memory::MemoryMirror;
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};
use std::collections::BTreeMap;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_dir_model.txt",
        ))),
        ..ProptestConfig::default()
    }
}

async fn run(steps: Vec<MirrorEntry>) -> Result<(), TestCaseError> {
    let tmp = tempfile::tempdir().unwrap();
    let dir = DirMirror::new(tmp.path());
    let mem = MemoryMirror::new();
    let mut model: BTreeMap<String, Vec<MirrorEntry>> = BTreeMap::new();

    for step in &steps {
        let name = step.ledger.as_str().to_string();
        let expected = apply(model.entry(name.clone()).or_default(), step);
        let d = dir.publish(step).await;
        let m = mem.publish(step).await;
        prop_assert_eq!(d.is_ok(), expected.is_ok(), "dir outcome for {:?}", step);
        prop_assert_eq!(m.is_ok(), expected.is_ok(), "memory outcome for {:?}", step);

        for (ledger, want) in &model {
            let id = LedgerId::new(ledger.clone());
            let got_dir = dir.entries(&id).await.unwrap();
            let got_mem = mem.entries(&id).await.unwrap();
            prop_assert!(got_dir.windows(2).all(|w| w[0].tree_size < w[1].tree_size));
            prop_assert!(got_mem.windows(2).all(|w| w[0].tree_size < w[1].tree_size));
            prop_assert_eq!(&got_dir, want);
            prop_assert_eq!(&got_mem, want);
        }
    }
    // Directory must have content only when something was accepted.
    prop_assert_eq!(
        snapshot_dir(tmp.path()).is_empty(),
        model.values().all(|v| v.is_empty())
    );
    Ok(())
}

proptest! {
    #![proptest_config(config())]

    // Feature: headers-and-mirror, Property 8
    // proves MIR-2.3
    // proves MIR-2.4
    // proves MIR-3.1
    #[test]
    fn entries_strictly_increase_and_match_model(
        steps in prop::collection::vec(entry_strategy(), 0..24)
    ) {
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        rt.block_on(run(steps))?;
    }
}
