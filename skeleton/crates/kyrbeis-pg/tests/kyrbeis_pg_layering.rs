//! Layering of the Postgres adapter: it depends inward only. No other adapter,
//! no API crate, no app crate, in `[dependencies]` or in `src`. It needs no
//! database. Dev-dependencies are test-only and are not scanned.
//! proves PGJ-1.2 (H17.3)
use std::fs;
use std::path::Path;

/// Crates the Postgres adapter must never depend on or name.
const FORBIDDEN: &[&str] = &[
    "kyrbeis-api",
    "kyrbeis-mcp",
    "kyrbeis-ots",
    "kyrbeis-btc-headers",
    "kyrbeis-mirror",
    "kyrbeis-verification",
    "witness",
    "invoices",
];

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}

fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + word.len()..].chars().next();
        !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
    })
}

/// Forbidden crates named as keys in the `[dependencies]` table.
fn manifest_violations(manifest: &str) -> Vec<String> {
    let mut in_deps = false;
    let mut found = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_deps = line == "[dependencies]";
            continue;
        }
        let key = line.split('=').next().unwrap_or("").trim();
        if in_deps && FORBIDDEN.contains(&key) {
            found.push(format!("dependency {key}"));
        }
    }
    found
}

/// Forbidden crates named in `use` lines or paths such as `kyrbeis_ots::x`.
fn source_violations(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in source.lines() {
        let code = line.split("//").next().unwrap_or("");
        for name in FORBIDDEN {
            let ident = name.replace('-', "_");
            if has_word(code, &ident) {
                found.push(format!("`{ident}` in `{}`", code.trim()));
            }
        }
    }
    found
}

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).expect("read dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn kyrbeis_pg_layering() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).expect("Cargo.toml");
    let mut found = manifest_violations(&manifest);
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    assert!(!files.is_empty(), "no source files found under src");
    for file in files {
        let text = fs::read_to_string(&file).expect("source file");
        for v in source_violations(&text) {
            found.push(format!("{}: {v}", file.display()));
        }
    }
    assert!(found.is_empty(), "layering violations: {found:#?}");
}

#[test]
fn layering_scan_flags_forbidden_manifest_and_source() {
    let manifest = "[dependencies]\nkyrbeis-ledger = { path = \"../kyrbeis-ledger\" }\n\
                    kyrbeis-ots = { path = \"../kyrbeis-ots\" }\n\
                    [dev-dependencies]\nkyrbeis-mirror = { path = \"../m\" }\n";
    assert_eq!(
        manifest_violations(manifest),
        vec!["dependency kyrbeis-ots"]
    );
    assert!(manifest_violations("[dependencies]\nkyrbeis-ledger = \"1\"\n").is_empty());
    assert_eq!(
        source_violations("use kyrbeis_ots::proof::Receipt;").len(),
        1
    );
    assert_eq!(source_violations("let x = kyrbeis_api::run();").len(), 1);
    assert!(source_violations("use kyrbeis_ledger::AppError;").is_empty());
    assert!(source_violations("use kyrbeis_sandbox::app::ports::Tamperer;").is_empty());
    assert!(source_violations("// use kyrbeis_ots::x;").is_empty());
}
