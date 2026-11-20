//! Layering smoke test; checks HDR-1.1, HDR-1.2, HDR-1.3, HDR-1.6.

use kyrbeis_test_support::layering::{
    assert_no_openssl_with_http, banned_hits, code_only, over_lines, path_deps, read, rs_files,
};
use std::path::PathBuf;

const CRATE: &str = "kyrbeis-btc-headers";
const PURE: [&str; 6] = ["error", "hexutil", "header", "pow", "accept", "agree"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn workspace_dependencies_are_anchoring_and_ledger_only() {
    let manifest = read(&root().join("Cargo.toml"));
    assert_eq!(
        path_deps(&manifest, "dependencies"),
        vec!["kyrbeis-anchoring", "kyrbeis-ledger"],
        "workspace dependencies changed"
    );
    for section in ["dev-dependencies", "build-dependencies"] {
        let extra = path_deps(&manifest, section);
        assert!(
            extra.is_empty(),
            "workspace crates in [{section}]: {extra:?}"
        );
    }
}

#[test]
fn pure_files_have_no_io_and_no_async() {
    const BANNED: [&str; 8] = [
        "async", "await", "std::fs", "std::net", "tokio", "reqwest", ".await", "std::env",
    ];
    let mut bad = Vec::new();
    for name in PURE {
        let code = code_only(&read(&root().join("src").join(format!("{name}.rs"))));
        for (n, needle) in banned_hits(&code, &BANNED) {
            bad.push(format!("src/{name}.rs:{n}: {needle}"));
        }
    }
    assert!(bad.is_empty(), "IO or async in pure files: {bad:?}");
}

#[test]
fn openssl_is_not_in_the_dependency_tree() {
    assert_no_openssl_with_http(CRATE);
}

#[test]
fn files_are_at_most_280_lines() {
    let mut files = rs_files(&root().join("src"));
    files.extend(rs_files(&root().join("tests")));
    assert!(!files.is_empty());
    let long = over_lines(&files, 280, &root());
    assert!(long.is_empty(), "files over 280 lines: {long:?}");
}
