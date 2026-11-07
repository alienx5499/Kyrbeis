//! Layering smoke test; checks HDR-1.1, HDR-1.2, HDR-1.3, HDR-1.6.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CRATE: &str = "kyrbeis-btc-headers";
const PURE: [&str; 6] = ["error", "hexutil", "header", "pow", "accept", "agree"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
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

/// Names of the dependencies in one `[section]` of a Cargo.toml that have a `path =`.
fn path_deps(manifest: &str, section: &str) -> Vec<String> {
    let header = format!("[{section}]");
    let mut inside = false;
    let mut out = Vec::new();
    for line in manifest.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == header;
        } else if inside
            && t.contains("path =")
            && let Some((k, _)) = t.split_once('=')
        {
            out.push(k.trim().to_string());
        }
    }
    out.sort();
    out
}

#[test]
fn workspace_dependencies_are_anchoring_and_ledger_only() {
    let manifest = read(&root().join("Cargo.toml"));
    assert_eq!(
        path_deps(&manifest, "dependencies"),
        vec!["kyrbeis-anchoring", "kyrbeis-ledger"],
        "workspace dependencies changed"
    );
    for section in ["dev-dependencies", "build-dependencies"] {
        let extra = path_deps(&manifest, section);
        assert!(
            extra.is_empty(),
            "workspace crates in [{section}]: {extra:?}"
        );
    }
}

#[test]
fn pure_files_have_no_io_and_no_async() {
    const BANNED: [&str; 8] = [
        "async", "await", "std::fs", "std::net", "tokio", "reqwest", ".await", "std::env",
    ];
    let mut bad = Vec::new();
    for name in PURE {
        let file = root().join("src").join(format!("{name}.rs"));
        let code = code_only(&read(&file));
        for (n, line) in code.lines().enumerate() {
            let tokens: Vec<&str> = line
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .collect();
            for needle in BANNED {
                let hit = if needle.contains("::") || needle.starts_with('.') {
                    line.contains(needle)
                } else {
                    tokens.contains(&needle)
                };
                if hit {
                    bad.push(format!("src/{name}.rs:{}: {needle}", n + 1));
                }
            }
        }
    }
    assert!(bad.is_empty(), "IO or async in pure files: {bad:?}");
}

#[test]
fn openssl_is_not_in_the_dependency_tree() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let out = match Command::new(cargo)
        .args(["tree", "--offline", "-i", "openssl", "-p", CRATE])
        .args(["--features", "http"])
        .output()
    {
        Ok(out) => out,
        Err(e) => {
            eprintln!("skipped: cargo cannot run: {e}");
            return;
        }
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if out.status.success() {
        assert!(
            stdout.trim().is_empty(),
            "openssl is in the tree:\n{stdout}"
        );
    } else if stderr.contains("did not match any packages") {
        // openssl is not in the lockfile at all: the strongest answer.
    } else if stderr.contains("offline") || stderr.contains("failed to download") {
        eprintln!("skipped: cargo cannot resolve offline: {stderr}");
    } else {
        panic!("cargo tree failed unexpectedly: {stderr}");
    }
}

#[test]
fn files_are_at_most_280_lines() {
    let mut files = rs_files(&root().join("src"));
    files.extend(rs_files(&root().join("tests")));
    assert!(!files.is_empty());
    let long: Vec<String> = files
        .iter()
        .map(|f| (f.display().to_string(), read(f).lines().count()))
        .filter(|(_, n)| *n > 280)
        .map(|(f, n)| format!("{f}: {n} lines"))
        .collect();
    assert!(long.is_empty(), "files over 280 lines: {long:?}");
}
