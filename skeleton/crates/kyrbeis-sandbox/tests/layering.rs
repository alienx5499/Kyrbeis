//! Layering smoke test with `std::fs` only, the same checks as the ledger crate's
//! `layering.rs`, adapted to this crate (structure-cleanup S13.3).
use kyrbeis_test_support::layering::{
    code_only, over_lines, read, rs_files, section_entries, starts_with_path, use_paths,
};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rel(path: &Path) -> String {
    kyrbeis_test_support::layering::rel(&root(), path)
}

#[test]
fn domain_does_not_import_app() {
    let mut bad = Vec::new();
    let files = rs_files(&root().join("src/domain"));
    assert!(!files.is_empty(), "no files under src/domain");
    for file in files {
        let code = code_only(&read(&file));
        if code.contains("crate::app") || code.contains("super::super::app") {
            bad.push(rel(&file));
        }
        for p in use_paths(&code) {
            if starts_with_path(&p, "crate::app") {
                bad.push(format!("{}: use {p}", rel(&file)));
            }
        }
    }
    assert!(bad.is_empty(), "domain references app: {bad:?}");
}

#[test]
fn app_imports_only_allowed_roots() {
    const ALLOWED: [&str; 8] = [
        "crate::domain",
        "crate::app",
        "kyrbeis_ledger",
        "kyrbeis_verification",
        "kyrbeis_anchoring",
        "std",
        "super",
        "self",
    ];
    let files = rs_files(&root().join("src/app"));
    assert!(!files.is_empty(), "no files under src/app");
    let mut bad = Vec::new();
    for file in files {
        let code = code_only(&read(&file));
        for p in use_paths(&code) {
            let root_path = p.split('{').next().unwrap_or(&p).trim_end_matches("::");
            let root_path = if root_path.is_empty() {
                p.as_str()
            } else {
                root_path
            };
            // A bare path naming a child module (`pub use ports::X;`) stays inside `app`.
            let first = root_path.split("::").next().unwrap_or("");
            let dir = file.parent().unwrap_or(Path::new(""));
            let is_child = dir.join(format!("{first}.rs")).exists() || dir.join(first).is_dir();
            if !is_child && !ALLOWED.iter().any(|a| starts_with_path(root_path, a)) {
                bad.push(format!("{}: use {p}", rel(&file)));
            }
        }
        // Paths written without a `use` must stay in the same allowed set.
        for (n, line) in code.lines().enumerate() {
            let mut rest = line;
            while let Some(i) = rest.find("crate::") {
                let tail = &rest[i..];
                let end = tail
                    .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
                    .unwrap_or(tail.len());
                let path = &tail[..end];
                let ok = ["crate::domain", "crate::app"]
                    .iter()
                    .any(|a| starts_with_path(path, a));
                if !ok {
                    bad.push(format!("{}:{}: {path}", rel(&file), n + 1));
                }
                rest = &tail[end.max(1)..];
            }
        }
    }
    assert!(bad.is_empty(), "app uses a disallowed root: {bad:?}");
}

#[test]
fn domain_has_no_async_clock_or_randomness() {
    const BANNED: [&str; 9] = [
        "async",
        "await",
        "SystemTime",
        "Instant",
        "chrono",
        "rand",
        "getrandom",
        "thread_rng",
        "OsRng",
    ];
    let mut bad = Vec::new();
    for file in rs_files(&root().join("src/domain")) {
        let code = code_only(&read(&file));
        for (n, line) in code.lines().enumerate() {
            for token in line.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
                if BANNED.contains(&token) {
                    bad.push(format!("{}:{}: {token}", rel(&file), n + 1));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "async, clock or randomness in domain: {bad:?}"
    );
}

#[test]
fn cargo_dependencies_are_exactly_the_skeleton_crates_and_serde_json() {
    let manifest = read(&root().join("Cargo.toml"));
    let mut deps = section_entries(&manifest, "dependencies")
        .into_iter()
        .map(|(k, _)| k)
        .collect::<Vec<_>>();
    deps.sort();
    assert_eq!(
        deps,
        vec![
            "kyrbeis-anchoring",
            "kyrbeis-ledger",
            "kyrbeis-verification",
            "serde_json"
        ],
        "runtime dependencies changed"
    );
    for banned in ["tokio", "async-trait", "futures", "rand", "chrono"] {
        assert!(
            !deps.iter().any(|d| d == banned),
            "{banned} is a runtime dependency"
        );
    }
}

#[test]
fn files_are_at_most_280_lines() {
    let mut files = rs_files(&root().join("src"));
    files.extend(rs_files(&root().join("tests")));
    assert!(!files.is_empty());
    let long = over_lines(&files, 280, &root());
    assert!(long.is_empty(), "files over 280 lines: {long:?}");
}
