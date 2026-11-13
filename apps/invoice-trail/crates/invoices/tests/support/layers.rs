//! Source-scanning helpers for the layering tests.
use super::scan::{files_under, read, rel, repo_root};
use std::path::PathBuf;

pub fn src_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Every `.rs` file under `src/<sub>` (the whole `src` when `sub` is empty).
pub fn rust_files(sub: &str) -> Vec<PathBuf> {
    let files: Vec<PathBuf> = files_under(&src_dir().join(sub))
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    assert!(!files.is_empty(), "no Rust files under src/{sub}");
    files
}

/// `file:line: text` for each non-comment line of `files` containing a needle.
pub fn hits(files: &[PathBuf], needles: &[&str]) -> Vec<String> {
    let _ = repo_root();
    let mut out = Vec::new();
    for path in files {
        for (i, line) in read(path).lines().enumerate() {
            let code = line.trim();
            if code.starts_with("//") {
                continue;
            }
            if needles.iter().any(|n| code.contains(n)) {
                out.push(format!("{}:{}: {code}", rel(path), i + 1));
            }
        }
    }
    out
}
