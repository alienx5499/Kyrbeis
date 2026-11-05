//! Layering smoke test with `std::fs` only; checks ANC-1.1, ANC-1.2, ANC-1.6.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn crates_dir() -> PathBuf {
    root().join("..")
}

fn rs_files(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let mut out: Vec<PathBuf> = entries
        .flat_map(|e| {
            let p = e.path();
            match (p.is_dir(), p.extension().is_some_and(|x| x == "rs")) {
                (true, _) => rs_files(&p),
                (false, true) => vec![p],
                _ => Vec::new(),
            }
        })
        .collect();
    out.sort();
    out
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

fn rel(path: &Path) -> String {
    path.strip_prefix(crates_dir())
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Source text with `//` comments and string-literal contents blanked out.
fn code_only(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let mut in_str = false;
        let mut prev = ' ';
        let mut kept = String::new();
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if !in_str && c == '/' && chars.get(i + 1) == Some(&'/') {
                break;
            }
            if c == '"' && prev != '\\' {
                in_str = !in_str;
                kept.push('"');
            } else if !in_str {
                kept.push(c);
            }
            prev = c;
            i += 1;
        }
        out.push_str(&kept);
        out.push('\n');
    }
    out
}

/// Every banned needle found in the code of every file under `dir`.
/// A needle with `::` is matched as text; a plain word is matched as a whole token.
fn violations(dir: &Path, banned: &[&str]) -> Vec<String> {
    let files = rs_files(dir);
    assert!(!files.is_empty(), "no files under {}", dir.display());
    let mut bad = Vec::new();
    for file in files {
        let code = code_only(&read(&file));
        for (n, line) in code.lines().enumerate() {
            let tokens: Vec<&str> = line
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .collect();
            for needle in banned {
                let hit = if needle.contains("::") {
                    line.contains(needle)
                } else {
                    tokens.contains(needle)
                };
                if hit {
                    bad.push(format!("{}:{}: {needle}", rel(&file), n + 1));
                }
            }
        }
    }
    bad
}

/// Entries (key, full line) of one `[section]` of a Cargo.toml.
fn section_entries(manifest: &str, section: &str) -> Vec<(String, String)> {
    let header = format!("[{section}]");
    let mut inside = false;
    let mut out = Vec::new();
    for line in manifest.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == header;
        } else if inside
            && !t.is_empty()
            && !t.starts_with('#')
            && let Some((k, _)) = t.split_once('=')
        {
            out.push((k.trim().to_string(), t.to_string()));
        }
    }
    out
}

fn workspace_deps(manifest: &str) -> Vec<(String, String)> {
    ["dependencies", "dev-dependencies", "build-dependencies"]
        .iter()
        .flat_map(|s| section_entries(manifest, s))
        .filter(|(k, line)| k.starts_with("kyrbeis-") || line.contains("path ="))
        .collect()
}

#[test]
fn domain_has_no_io_and_no_async() {
    const BANNED: [&str; 8] = [
        "async", "await", "std::fs", "std::net", "tokio", "sqlx", "reqwest", ".await",
    ];
    let bad = violations(&root().join("src/domain"), &BANNED);
    assert!(bad.is_empty(), "IO or async in src/domain: {bad:?}");
}

#[test]
fn app_uses_ports_only() {
    const BANNED: [&str; 6] = [
        "kyrbeis_pg",
        "sqlx",
        "reqwest",
        "tokio",
        "kyrbeis_ots::client",
        "kyrbeis_ots::CalendarClient",
    ];
    let bad = violations(&root().join("src/app"), &BANNED);
    assert!(bad.is_empty(), "concrete adapter in src/app: {bad:?}");
}

#[test]
fn anchoring_depends_only_on_ledger_hash_and_ots_without_http() {
    let manifest = read(&root().join("Cargo.toml"));
    let mut names: Vec<String> = workspace_deps(&manifest)
        .into_iter()
        .filter(|(_, line)| line.contains("path ="))
        .map(|(k, _)| k)
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec!["kyrbeis-hash", "kyrbeis-ledger", "kyrbeis-ots"],
        "workspace dependencies changed"
    );
    let ots = section_entries(&manifest, "dependencies")
        .into_iter()
        .find(|(k, _)| k == "kyrbeis-ots")
        .expect("kyrbeis-ots dependency missing")
        .1;
    assert!(
        ots.contains("default-features = false"),
        "kyrbeis-ots must set default-features = false: {ots}"
    );
    assert!(
        !ots.contains("http"),
        "kyrbeis-ots `http` must stay off: {ots}"
    );
}

#[test]
fn ots_has_no_workspace_dependency() {
    let manifest = read(&crates_dir().join("kyrbeis-ots/Cargo.toml"));
    let found = workspace_deps(&manifest);
    assert!(
        found.is_empty(),
        "kyrbeis-ots depends on workspace crates: {found:?}"
    );
}

#[test]
fn new_crates_are_workspace_members() {
    let top = root().join("../../../Cargo.toml");
    let manifest = read(&top);
    assert!(
        manifest.contains("\"skeleton/crates/*\""),
        "root Cargo.toml no longer globs skeleton/crates/*"
    );
    for name in ["kyrbeis-anchoring", "kyrbeis-ots"] {
        assert!(
            crates_dir().join(name).join("Cargo.toml").is_file(),
            "{name} has no Cargo.toml under skeleton/crates"
        );
    }
}

#[test]
fn new_crate_files_are_at_most_280_lines() {
    let mut files = Vec::new();
    for name in ["kyrbeis-anchoring", "kyrbeis-ots"] {
        for sub in ["src", "tests"] {
            files.extend(rs_files(&crates_dir().join(name).join(sub)));
        }
    }
    assert!(!files.is_empty());
    let long: Vec<String> = files
        .iter()
        .map(|f| (rel(f), read(f).lines().count()))
        .filter(|(_, n)| *n > 280)
        .map(|(f, n)| format!("{f}: {n} lines"))
        .collect();
    assert!(long.is_empty(), "files over 280 lines: {long:?}");
}
