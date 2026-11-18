//! Structure tests for Agent Witness: dependencies, file size and repo wiring.

use crate::support::scan::*;
use std::path::PathBuf;

/// Returns the offending lines of one Cargo.toml: dependency entries that name a
/// `kyrbeis-*` crate or point into `skeleton/`.
fn skeleton_dependencies(manifest: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut in_deps = false;
    for raw in manifest.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            let header = line.trim_matches(|c| c == '[' || c == ']');
            in_deps = header.contains("dependencies");
            let table_key = header.rsplit('.').next().unwrap_or("");
            if in_deps && header.contains("dependencies.") && table_key.starts_with("kyrbeis") {
                found.push(line.to_string());
            }
            continue;
        }
        if !in_deps || line.starts_with('#') || line.is_empty() {
            continue;
        }
        let key = line
            .split('=')
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches('"');
        if key.starts_with("kyrbeis") || line.contains("skeleton/") {
            found.push(line.to_string());
        }
    }
    found
}

// proves W10.3
#[test]
fn no_skeleton_crate_dependency() {
    let manifests: Vec<PathBuf> = files_under(&app_root())
        .into_iter()
        .filter(|p| p.file_name().is_some_and(|n| n == "Cargo.toml"))
        .collect();
    assert!(
        !manifests.is_empty(),
        "no Cargo.toml under apps/agent-witness"
    );
    for manifest in manifests {
        let hits = skeleton_dependencies(&read(&manifest));
        assert!(
            hits.is_empty(),
            "{} depends on a skeleton crate: {hits:?}",
            rel(&manifest)
        );
    }
}

// proves W10.4
#[test]
fn files_at_most_280_lines() {
    const EXTENSIONS: [&str; 7] = ["rs", "ts", "tsx", "js", "mjs", "cjs", "css"];
    let mut too_long = Vec::new();
    for path in files_under(&app_root()) {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !EXTENSIONS.contains(&ext) {
            continue;
        }
        let lines = read(&path).lines().count();
        if lines > 280 {
            too_long.push(format!("{} has {lines} lines", rel(&path)));
        }
    }
    assert!(too_long.is_empty(), "files over 280 lines: {too_long:?}");
}

fn has_line(text: &str, wanted: &str) -> bool {
    text.lines().any(|l| l.trim() == wanted)
}

fn quoted_entries(text: &str) -> Vec<String> {
    text.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

// proves W10.6, W10.7, W7.2
#[test]
fn repo_edits_present() {
    let root = repo_root();

    let cargo = read(&root.join("Cargo.toml"));
    let members = cargo
        .lines()
        .find(|l| l.trim_start().starts_with("members"))
        .map(quoted_entries)
        .unwrap_or_default();
    assert!(
        members.iter().any(|m| m == "apps/agent-witness/crates/*"),
        "Cargo.toml members lack apps/agent-witness/crates/*: {members:?}"
    );

    let pnpm = read(&root.join("pnpm-workspace.yaml"));
    assert!(
        pnpm.lines().any(|l| {
            l.trim()
                .trim_start_matches('-')
                .trim()
                .trim_matches(|c| c == '"' || c == '\'')
                == "apps/agent-witness/web"
        }),
        "pnpm-workspace.yaml lacks apps/agent-witness/web"
    );

    assert!(
        has_line(&read(&root.join(".gitignore")), "witness.replay.log"),
        ".gitignore lacks witness.replay.log"
    );

    assert!(
        has_line(
            &read(&root.join(".env.example")),
            "AGENT_WITNESS_LEDGER_ID="
        ),
        ".env.example lacks AGENT_WITNESS_LEDGER_ID="
    );
}

// proves W10.1
#[test]
fn domain_has_no_io_or_async() {
    let src = src_dir();
    let mut domain = vec![src.join("domain.rs")];
    domain.extend(rust_files(&src.join("domain")));
    let io_banned = [
        "async",
        "await",
        "std::fs",
        "std::net",
        "std::io",
        "std::env",
        "std::process",
        "tokio",
        "reqwest",
    ];
    let mut found = violations(&domain, &io_banned);

    let mut app = vec![src.join("app.rs")];
    app.extend(rust_files(&src.join("app")));
    let app_banned = [
        "reqwest",
        "std::fs",
        "std::net",
        "std::process",
        "crate::adapters",
        "adapters::",
    ];
    found.extend(violations(&app, &app_banned));
    assert!(found.is_empty(), "layer violations: {found:?}");
}

// proves W10.2
#[test]
fn adapters_built_only_in_main() {
    let src = src_dir();
    let adapters_dir = src.join("adapters");
    let adapters_file = src.join("adapters.rs");
    let main_file = src.join("main.rs");
    let files: Vec<PathBuf> = rust_files(&src)
        .into_iter()
        .filter(|p| !p.starts_with(&adapters_dir) && *p != adapters_file && *p != main_file)
        .collect();
    assert!(!files.is_empty(), "no source files scanned under src/");
    let found = violations(&files, &["HttpPort::new", "FileSource::new"]);
    assert!(
        found.is_empty(),
        "adapter constructed outside main.rs: {found:?}"
    );
}

// proves S9.1, S9.2
#[test]
fn witness_domain_has_no_wire_names() {
    let src = src_dir();
    let mut domain = vec![src.join("domain.rs")];
    domain.extend(rust_files(&src.join("domain")));
    let found = violations(&domain, &["input_sha256", "output_sha256"]);
    assert!(found.is_empty(), "domain holds hook wire names: {found:?}");

    let adapter = src.join("adapters").join("line_json.rs");
    assert!(adapter.exists(), "{} does not exist", rel(&adapter));
    let text = read(&adapter);
    for needle in ["input_sha256", "output_sha256", "parse_line"] {
        assert!(text.contains(needle), "{} lacks `{needle}`", rel(&adapter));
    }
}
