//! T11: adapter crates take their settings as arguments; only `compose.rs`
//! and test helpers read the process environment.
use std::fs;
use std::path::{Path, PathBuf};

const ADAPTERS: [&str; 4] = [
    "kyrbeis-pg",
    "kyrbeis-ots",
    "kyrbeis-btc-headers",
    "kyrbeis-mirror",
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read src dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn adapters_read_no_env() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../skeleton/crates");
    let mut hits = Vec::new();
    for name in ADAPTERS {
        let mut files = Vec::new();
        rust_files(&crates.join(name).join("src"), &mut files);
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
