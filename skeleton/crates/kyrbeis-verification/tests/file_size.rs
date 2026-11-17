//! Source files stay small: every `.rs` file under `src/` and `tests/` has at most 280 lines.
//! proves H17.4

use std::fs;
use std::path::{Path, PathBuf};

const LIMIT: usize = 280;

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn exceeds_limit(text: &str) -> bool {
    text.lines().count() > LIMIT
}

#[test]
fn verification_files_are_at_most_280_lines() {
    // proves H17.4
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    rust_files(&root.join("tests"), &mut files);
    assert!(!files.is_empty(), "no source files found");
    let too_long: Vec<String> = files
        .iter()
        .filter(|f| exceeds_limit(&fs::read_to_string(f).expect("read source")))
        .map(|f| f.display().to_string())
        .collect();
    assert!(too_long.is_empty(), "over {LIMIT} lines: {too_long:?}");
}

#[test]
fn line_limit_scan_rejects_281_lines() {
    // proves H17.4
    let long = "// line\n".repeat(LIMIT + 1);
    let ok = "// line\n".repeat(LIMIT);
    assert!(exceeds_limit(&long));
    assert!(!exceeds_limit(&ok));
}
