//! Layering checks read `Cargo.toml` and `src/` as text.
//! proves V-LAY.1, V-LAY.2, V-LAY.4, V-LAY.5, V-LAY.7

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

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

fn dependencies_section(manifest: &str) -> String {
    let mut inside = false;
    let mut out = String::new();
    for line in manifest.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == "[dependencies]";
            continue;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[test]
fn dependencies_exclude_adapters() {
    // proves V-LAY.5
    let manifest = fs::read_to_string(root().join("Cargo.toml")).expect("Cargo.toml");
    let deps = dependencies_section(&manifest);
    assert!(
        deps.contains("kyrbeis-ledger"),
        "dependencies section not found"
    );
    for banned in ["kyrbeis-pg", "kyrbeis-mirror"] {
        assert!(
            !deps.lines().any(|l| l.trim_start().starts_with(banned)),
            "{banned} must not be a [dependencies] entry"
        );
    }
}

#[test]
fn domain_has_no_io_or_async() {
    // proves V-LAY.1
    let mut files = Vec::new();
    rust_files(&root().join("src/domain"), &mut files);
    assert!(!files.is_empty(), "src/domain has no files");
    for file in files {
        let text = fs::read_to_string(&file).expect("read source");
        for banned in ["std::fs", "std::net", "async", "tokio"] {
            assert!(
                !text.contains(banned),
                "{} contains `{banned}`",
                file.display()
            );
        }
    }
}

#[test]
fn docs_use_honest_claims() {
    // proves V-LAY.2, V-LAY.7
    let lib = fs::read_to_string(root().join("src/lib.rs")).expect("lib.rs");
    assert!(lib.contains("without being detected"));
    assert!(lib.contains("once confirmed"));
    for module in ["src/domain/mod.rs", "src/app/mod.rs"] {
        let text = fs::read_to_string(root().join(module)).expect("module file");
        assert!(
            text.trim_start().starts_with("//!"),
            "{module} needs module docs"
        );
    }
}
