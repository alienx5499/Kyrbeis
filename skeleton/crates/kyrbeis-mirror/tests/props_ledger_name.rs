//! Property 12: ledger names are single path components, and DirMirror writes
//! only inside its own directory.
mod common;
use common::entry;
use kyrbeis_anchoring::app::mirror::Mirror;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_mirror::dir::DirMirror;
use kyrbeis_mirror::ledger_name::check;
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};
use std::path::{Path, PathBuf};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_ledger_name.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn names() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        prop::collection::vec(
            prop::sample::select(vec!["..", ".", "/", "\\", "a", "\0", ".jsonl", "b", "\n"]),
            0..6
        )
        .prop_map(|v| v.concat()),
    ]
}

fn all_paths(at: &Path, out: &mut Vec<PathBuf>) {
    for item in std::fs::read_dir(at).unwrap() {
        let p = item.unwrap().path();
        out.push(p.clone());
        if p.is_dir() {
            all_paths(&p, out);
        }
    }
}

proptest! {
    #![proptest_config(config())]

    // Feature: headers-and-mirror, Property 12
    // proves MIR-4.6
    #[test]
    fn ok_names_are_single_components_and_dir_mirror_stays_inside(name in names()) {
        let id = LedgerId::new(name.clone());
        if let Ok(s) = check(&id) {
            prop_assert!(!s.contains('/') && !s.contains('\\') && !s.contains('\0'));
            prop_assert!(s != "." && s != "..");
        }

        let parent = tempfile::tempdir().unwrap();
        let mirror_dir = parent.path().join("mirror");
        std::fs::create_dir(&mirror_dir).unwrap();
        let m = DirMirror::new(&mirror_dir);
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let _ = rt.block_on(m.publish(&entry(&name, 1, 1, Some(vec![1]))));

        let top: Vec<_> = std::fs::read_dir(parent.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        prop_assert_eq!(top, vec![mirror_dir.clone()]);
        let mut created = Vec::new();
        all_paths(&mirror_dir, &mut created);
        for p in created {
            prop_assert!(p.starts_with(&mirror_dir));
        }
    }
}
