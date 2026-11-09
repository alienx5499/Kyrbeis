// proves API-1.2, API-1.4: compose.rs is the only composition root, and no
// file of the crate is longer than 280 lines.
use std::fs;
use std::path::{Path, PathBuf};

const MAX_LINES: usize = 280;
const ADAPTERS: [&str; 4] = [
    "kyrbeis_pg",
    "kyrbeis_ots",
    "kyrbeis_btc_headers",
    "kyrbeis_mirror",
];

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn files_under(rel: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let dir = crate_dir().join(rel);
    if dir.exists() {
        rust_files(&dir, &mut out);
    }
    out
}

fn rel(path: &Path) -> String {
    path.strip_prefix(crate_dir())
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

/// Lines that are not comments, so doc text may name an adapter.
fn code(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn no_file_of_the_crate_is_over_280_lines() {
    let mut files = files_under("src");
    files.extend(files_under("tests"));
    assert!(!files.is_empty());
    for f in files {
        let n = fs::read_to_string(&f).unwrap().lines().count();
        assert!(n <= MAX_LINES, "{} has {n} lines", rel(&f));
    }
}

#[test]
fn adapter_crates_are_named_only_in_compose_and_memory_wiring() {
    for f in files_under("src") {
        let name = rel(&f);
        if name == "src/compose.rs" || name == "src/memory_wiring.rs" {
            continue;
        }
        let text = code(&f);
        for adapter in ADAPTERS {
            assert!(!text.contains(adapter), "{name} uses {adapter}");
        }
    }
}

#[test]
fn routes_and_loops_depend_only_on_backend_and_ports() {
    let mut files = files_under("src/routes");
    files.extend(files_under("src/loops"));
    assert!(!files.is_empty());
    for f in files {
        let name = rel(&f);
        let text = code(&f);
        for banned in [
            "sqlx",
            "crate::compose",
            "crate::memory_wiring",
            "PgWiring",
            "PgCatalog",
        ] {
            assert!(!text.contains(banned), "{name} uses {banned}");
        }
    }
}

#[test]
fn sqlx_is_used_only_by_the_postgres_catalog_and_compose() {
    for f in files_under("src") {
        let name = rel(&f);
        if name == "src/compose.rs" || name == "src/catalog_pg.rs" {
            continue;
        }
        assert!(!code(&f).contains("sqlx"), "{name} uses sqlx");
    }
}

#[test]
fn only_compose_builds_the_postgres_catalog_and_wiring() {
    for f in files_under("src") {
        let name = rel(&f);
        if name == "src/compose.rs" || name == "src/catalog_pg.rs" {
            continue;
        }
        let text = code(&f);
        assert!(!text.contains("PgCatalog"), "{name} names PgCatalog");
        assert!(!text.contains("PgWiring"), "{name} names PgWiring");
    }
}

#[test]
fn main_goes_through_compose_only() {
    let main = code(&crate_dir().join("src/main.rs"));
    assert!(main.contains("compose::"), "main.rs does not call compose");
    assert!(
        main.contains("spawn_loops"),
        "main.rs does not spawn the loops"
    );
}

#[test]
fn the_mcp_crate_uses_no_adapter_crate() {
    for f in files_under("../kyrbeis-mcp/src") {
        let text = code(&f);
        for adapter in ADAPTERS {
            assert!(!text.contains(adapter), "{} uses {adapter}", f.display());
        }
    }
}
