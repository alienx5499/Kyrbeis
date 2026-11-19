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

/// SQL lives in `kyrbeis-pg`; this crate only wires its adapters.
#[test]
fn no_source_file_uses_sqlx() {
    for f in files_under("src") {
        assert!(!code(&f).contains("sqlx"), "{} uses sqlx", rel(&f));
    }
}

#[test]
fn only_compose_builds_the_postgres_catalog_and_wiring() {
    for f in files_under("src") {
        let name = rel(&f);
        if name == "src/compose.rs" {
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

// proves H9.2: the sandbox database URL is read only in config.rs and compose.rs.
fn sandbox_var_name() -> String {
    ["KYRBEIS_SANDBOX", "DATABASE_URL"].join("_")
}

/// Names of the files (relative path, source text) that mention the variable.
fn sandbox_readers(sources: &[(String, String)]) -> Vec<String> {
    let needle = sandbox_var_name();
    sources
        .iter()
        .filter(|(name, text)| {
            name != "src/config.rs" && name != "src/compose.rs" && text.contains(&needle)
        })
        .map(|(name, _)| name.clone())
        .collect()
}

#[test]
fn sandbox_secret_url_read_only_in_config_and_compose() {
    let sources: Vec<(String, String)> = files_under("src")
        .iter()
        .map(|f| (rel(f), fs::read_to_string(f).unwrap()))
        .collect();
    assert!(!sources.is_empty());
    let offenders = sandbox_readers(&sources);
    assert!(
        offenders.is_empty(),
        "sandbox url read outside config/compose: {offenders:?}"
    );
}

#[test]
fn sandbox_scan_flags_the_name_in_another_file() {
    let planted = format!("std::env::var(\"{}\")", sandbox_var_name());
    let sources = vec![
        ("src/config.rs".to_string(), planted.clone()),
        ("src/routes/leak.rs".to_string(), planted),
    ];
    assert_eq!(sandbox_readers(&sources), vec!["src/routes/leak.rs"]);
}

// proves HDR-1.3 (H17.5): the HTTP stack of the adapter crates is optional
// and enabled only through the `http` feature. Only `[dependencies]` is
// checked: `[dev-dependencies]` (tokio for the adapter tests, and the
// `http-body` dev-dependency of this crate) are not built into the library
// and are exempt.
fn manifest_section_lines<'a>(manifest: &'a str, section: &str) -> Vec<&'a str> {
    let mut in_section = false;
    let mut out = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_section = line == format!("[{section}]");
        } else if in_section && !line.is_empty() && !line.starts_with('#') {
            out.push(line);
        }
    }
    out
}
fn http_feature_deps(manifest: &str) -> Vec<String> {
    let line = manifest_section_lines(manifest, "features")
        .into_iter()
        .find(|l| l.starts_with("http") && l.contains('='))
        .unwrap_or("");
    line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-' || c == ':'))
        .filter_map(|w| w.strip_prefix("dep:"))
        .map(str::to_string)
        .collect()
}
/// Problems with the HTTP dependencies of one manifest; empty when clean.
fn http_dep_problems(manifest: &str) -> Vec<String> {
    let http = http_feature_deps(manifest);
    let mut problems = Vec::new();
    if http.is_empty() {
        problems.push("feature `http` enables no `dep:` dependency".to_string());
    }
    let deps = manifest_section_lines(manifest, "dependencies");
    let features = manifest_section_lines(manifest, "features");
    for name in &http {
        match deps.iter().find(|l| l.starts_with(&format!("{name} "))) {
            None => problems.push(format!("{name}: not in [dependencies]")),
            Some(l) if !l.contains("optional = true") => {
                problems.push(format!("{name}: not `optional = true`"))
            }
            Some(_) => {}
        }
        let elsewhere = features
            .iter()
            .any(|l| !l.starts_with("http") && l.contains(&format!("dep:{name}")));
        if elsewhere {
            problems.push(format!("{name}: enabled by a feature other than `http`"));
        }
    }
    problems
}
#[test]
fn http_deps_are_optional_behind_feature() {
    for krate in ["kyrbeis-btc-headers", "kyrbeis-mirror"] {
        let path = crate_dir().join("..").join(krate).join("Cargo.toml");
        let manifest = fs::read_to_string(&path).unwrap();
        let http = http_feature_deps(&manifest);
        assert!(
            http.iter().any(|d| d == "reqwest") && http.iter().any(|d| d == "tokio"),
            "{krate}: `http` must gate reqwest and tokio, found {http:?}"
        );
        assert_eq!(
            http_dep_problems(&manifest),
            Vec::<String>::new(),
            "{krate}"
        );
    }
}
#[test]
fn http_dep_scan_flags_a_non_optional_dependency() {
    let manifest = "[features]\nhttp = [\"dep:axum\", \"dep:tokio\"]\n\n[dependencies]\n\
        axum = \"0.8\"\ntokio = { version = \"1\", optional = true }\n\n\
        [dev-dependencies]\nhttp-body = \"1\"\n";
    assert_eq!(
        http_dep_problems(manifest),
        vec!["axum: not `optional = true`".to_string()]
    );
}

/// The memory wiring and fake clocks are test wiring: a release build leaves them out.
#[test]
fn test_wiring_is_behind_the_test_support_feature() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let lib = fs::read_to_string(root.join("src/lib.rs")).unwrap();
    for m in ["memory_sandbox", "memory_wiring"] {
        let gated = format!("#[cfg(feature = \"test-support\")]\npub mod {m};");
        assert!(lib.contains(&gated), "{m} is not gated");
    }
    let anchoring = fs::read_to_string(root.join("../kyrbeis-anchoring/src/app/mod.rs")).unwrap();
    assert!(anchoring.contains("#[cfg(any(test, feature = \"test-support\"))]\npub mod memory;"));
}
