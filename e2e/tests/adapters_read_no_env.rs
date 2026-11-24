//! T11: adapter crates take their settings as arguments; only `compose.rs`
//! and test helpers read the process environment.
use kyrbeis_test_support::layering::rs_files;
use std::fs;
use std::path::Path;

const ADAPTERS: [&str; 4] = [
    "kyrbeis-pg",
    "kyrbeis-ots",
    "kyrbeis-btc-headers",
    "kyrbeis-mirror",
];

#[test]
fn adapters_read_no_env() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../skeleton/crates");
    let mut hits = Vec::new();
    for name in ADAPTERS {
        let files = rs_files(&crates.join(name).join("src"));
        assert!(!files.is_empty(), "no sources found for {name}");
        for file in files {
            let text = fs::read_to_string(&file).expect("read source");
            for (i, line) in text.lines().enumerate() {
                let uses_env = line.contains("std::env")
                    || (line.contains("use std::") && line.contains("env"))
                    || line.contains("env::var");
                if uses_env {
                    let rel = file.strip_prefix(&crates).unwrap_or(&file);
                    hits.push(format!("{}:{}", rel.display(), i + 1));
                }
            }
        }
    }
    assert!(hits.is_empty(), "adapters read the environment: {hits:#?}");
}
