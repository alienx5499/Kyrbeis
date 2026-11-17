//! Feature: agent-witness, Property 1: redact_path never leaks a rooted or traversing path
//!
//! Validates: Requirements W4.6

use std::path::PathBuf;

use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use witness::adapters::redact_path::redact_path;
use witness::domain::PathField;

fn segment() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("..".to_string()),
        Just(".".to_string()),
        Just(String::new()),
        Just(".env".to_string()),
        Just(".env.local".to_string()),
        Just("fake.pem".to_string()),
        Just("fake.key".to_string()),
        Just("src".to_string()),
        Just("naïve-ファイル".to_string()),
        "[a-zA-Z0-9_.-]{1,8}",
        "\\PC{0,6}",
    ]
}

fn separator() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just("/"), Just("\\"), Just("//")]
}

fn raw_path(root: String) -> impl Strategy<Value = String> {
    let structured = (
        prop_oneof![
            Just(String::new()),
            Just("/".to_string()),
            Just("\\".to_string()),
            Just(format!("{root}/")),
            Just(root.clone()),
        ],
        prop::collection::vec((segment(), separator()), 0..6),
    )
        .prop_map(|(prefix, parts)| {
            let mut out = prefix;
            for (seg, sep) in parts {
                out.push_str(&seg);
                out.push_str(sep);
            }
            out
        });
    prop_oneof![Just(String::new()), "\\PC{0,40}", structured]
}

fn temp_repo_root() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("witness-redact-prop-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp repo root");
    dir
}

// proves W4.6
proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/redact_path_property.txt",
        ))),
        ..ProptestConfig::with_cases(256)
    })]

    #[test]
    fn redact_path_never_rooted_or_traversing(
        raw in raw_path(temp_repo_root().to_string_lossy().into_owned())
    ) {
        let root = temp_repo_root();
        match redact_path(&raw, &root) {
            PathField::Redacted | PathField::OutsideRepo | PathField::NoFile => {}
            PathField::Repo(p) => {
                prop_assert!(!p.starts_with('/'), "rooted path leaked: {:?}", p);
                prop_assert!(
                    !p.split(['/', '\\']).any(|s| s == ".."),
                    "traversing path leaked: {:?}",
                    p
                );
            }
        }
    }
}
