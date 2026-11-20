//! Layering smoke test with `std::fs` only; checks ANC-1.1, ANC-1.2, ANC-1.6.

use kyrbeis_test_support::layering::{
    SELF_NAME, banned_hits, code_only, over_lines, read, rs_files, section_entries,
};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn crates_dir() -> PathBuf {
    root().join("..")
}

fn rel(path: &Path) -> String {
    kyrbeis_test_support::layering::rel(&crates_dir(), path)
}

/// Every banned needle found in the code of every file under `dir`.
fn violations(dir: &Path, banned: &[&str]) -> Vec<String> {
    let files = rs_files(dir);
    assert!(!files.is_empty(), "no files under {}", dir.display());
    let mut bad = Vec::new();
    for file in files {
        for (n, needle) in banned_hits(&code_only(&read(&file)), banned) {
            bad.push(format!("{}:{n}: {needle}", rel(&file)));
        }
    }
    bad
}

fn workspace_deps(manifest: &str) -> Vec<(String, String)> {
    ["dependencies", "dev-dependencies", "build-dependencies"]
        .iter()
        .flat_map(|s| section_entries(manifest, s))
        .filter(|(k, line)| k.starts_with("kyrbeis-") || line.contains("path ="))
        .filter(|(k, _)| k != SELF_NAME)
        .collect()
}

#[test]
fn domain_has_no_io_and_no_async() {
    const BANNED: [&str; 8] = [
        "async", "await", "std::fs", "std::net", "tokio", "sqlx", "reqwest", ".await",
    ];
    let bad = violations(&root().join("src/domain"), &BANNED);
    assert!(bad.is_empty(), "IO or async in src/domain: {bad:?}");
}

#[test]
fn app_uses_ports_only() {
    const BANNED: [&str; 6] = [
        "kyrbeis_pg",
        "sqlx",
        "reqwest",
        "tokio",
        "kyrbeis_ots::client",
        "kyrbeis_ots::CalendarClient",
    ];
    let bad = violations(&root().join("src/app"), &BANNED);
    assert!(bad.is_empty(), "concrete adapter in src/app: {bad:?}");
}

#[test]
fn anchoring_depends_only_on_ledger_hash_and_ots_without_http() {
    let manifest = read(&root().join("Cargo.toml"));
    let mut names: Vec<String> = workspace_deps(&manifest)
        .into_iter()
        .filter(|(_, line)| line.contains("path ="))
        // The self dev-dependency only turns on `test-support` for these tests.
        .filter(|(k, _)| k != "kyrbeis-anchoring")
        .map(|(k, _)| k)
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec!["kyrbeis-hash", "kyrbeis-ledger", "kyrbeis-ots"],
        "workspace dependencies changed"
    );
    let ots = section_entries(&manifest, "dependencies")
        .into_iter()
        .find(|(k, _)| k == "kyrbeis-ots")
        .expect("kyrbeis-ots dependency missing")
        .1;
    assert!(
        ots.contains("default-features = false"),
        "kyrbeis-ots must set default-features = false: {ots}"
    );
    assert!(
        !ots.contains("http"),
        "kyrbeis-ots `http` must stay off: {ots}"
    );
}

#[test]
fn ots_has_no_workspace_dependency() {
    let manifest = read(&crates_dir().join("kyrbeis-ots/Cargo.toml"));
    let found = workspace_deps(&manifest);
    assert!(
        found.is_empty(),
        "kyrbeis-ots depends on workspace crates: {found:?}"
    );
}

#[test]
fn new_crates_are_workspace_members() {
    let top = root().join("../../../Cargo.toml");
    let manifest = read(&top);
    assert!(
        manifest.contains("\"skeleton/crates/*\""),
        "root Cargo.toml no longer globs skeleton/crates/*"
    );
    for name in ["kyrbeis-anchoring", "kyrbeis-ots"] {
        assert!(
            crates_dir().join(name).join("Cargo.toml").is_file(),
            "{name} has no Cargo.toml under skeleton/crates"
        );
    }
}

#[test]
fn new_crate_files_are_at_most_280_lines() {
    let mut files = Vec::new();
    for name in ["kyrbeis-anchoring", "kyrbeis-ots"] {
        for sub in ["src", "tests"] {
            files.extend(rs_files(&crates_dir().join(name).join(sub)));
        }
    }
    assert!(!files.is_empty());
    let long = over_lines(&files, 280, &crates_dir());
    assert!(long.is_empty(), "files over 280 lines: {long:?}");
}
