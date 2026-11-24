//! Source files stay small: every `.rs` file under `src/` and `tests/` has at most 280 lines.
//! proves H17.4

use kyrbeis_test_support::layering::rs_files;
use std::fs;
use std::path::PathBuf;

const LIMIT: usize = 280;

fn exceeds_limit(text: &str) -> bool {
    text.lines().count() > LIMIT
}

#[test]
fn verification_files_are_at_most_280_lines() {
    // proves H17.4
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut files = rs_files(&root.join("src"));
    files.extend(rs_files(&root.join("tests")));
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
