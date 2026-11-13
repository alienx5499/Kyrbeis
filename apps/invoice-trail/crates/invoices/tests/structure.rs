//! Structure tests for Invoice Trail: dependencies, file size and repo wiring.

use crate::support::layers::{hits, rust_files};
use crate::support::scan::*;
use std::path::PathBuf;

/// Returns the offending lines of one Cargo.toml: dependency entries that name a
/// `kyrbeis-*` crate, point into `skeleton/`, or pull in `uuid`.
fn forbidden_dependencies(manifest: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut in_deps = false;
    for raw in manifest.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            let header = line.trim_matches(|c| c == '[' || c == ']');
            in_deps = header.contains("dependencies");
            let table_key = header.rsplit('.').next().unwrap_or("");
            if in_deps
                && header.contains("dependencies.")
                && (table_key.starts_with("kyrbeis") || table_key == "uuid")
            {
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
        if key.starts_with("kyrbeis") || key == "uuid" || line.contains("skeleton/") {
            found.push(line.to_string());
        }
    }
    found
}

// proves I15.4
#[test]
fn no_skeleton_crate_dependency() {
    let manifests: Vec<PathBuf> = files_under(&app_root())
        .into_iter()
        .filter(|p| p.file_name().is_some_and(|n| n == "Cargo.toml"))
        .collect();
    assert!(
        !manifests.is_empty(),
        "no Cargo.toml under apps/invoice-trail"
    );
    for manifest in manifests {
        let hits = forbidden_dependencies(&read(&manifest));
        assert!(
            hits.is_empty(),
            "{} depends on a skeleton crate or uuid: {hits:?}",
            rel(&manifest)
        );
    }
}

// proves I15.5
#[test]
fn files_at_most_280_lines() {
    const EXTENSIONS: [&str; 7] = ["rs", "ts", "tsx", "js", "mjs", "cjs", "css"];
    let root = app_root();
    let mut scanned = 0;
    let mut too_long = Vec::new();
    for dir in ["crates/invoices", "web", "verifier"] {
        for path in files_under(&root.join(dir)) {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !EXTENSIONS.contains(&ext) {
                continue;
            }
            scanned += 1;
            let lines = read(&path).lines().count();
            if lines > 280 {
                too_long.push(format!("{} has {lines} lines", rel(&path)));
            }
        }
    }
    assert!(scanned > 0, "no source files scanned");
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

fn pnpm_has(pnpm: &str, entry: &str) -> bool {
    pnpm.lines().any(|l| {
        l.trim()
            .trim_start_matches('-')
            .trim()
            .trim_matches(|c| c == '"' || c == '\'')
            == entry
    })
}

// proves I13.2, I15.8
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
        members.iter().any(|m| m == "apps/invoice-trail/crates/*"),
        "Cargo.toml members lack apps/invoice-trail/crates/*: {members:?}"
    );

    let pnpm = read(&root.join("pnpm-workspace.yaml"));
    for entry in ["apps/invoice-trail/web", "apps/invoice-trail/verifier"] {
        assert!(pnpm_has(&pnpm, entry), "pnpm-workspace.yaml lacks {entry}");
    }

    let dockerfile = read(&root.join("Dockerfile"));
    assert!(
        has_line(
            &dockerfile,
            "COPY apps/invoice-trail/crates apps/invoice-trail/crates"
        ),
        "Dockerfile lacks the invoice-trail COPY line"
    );

    assert!(
        has_line(
            &read(&root.join(".env.example")),
            "INVOICE_TRAIL_LEDGER_ID="
        ),
        ".env.example lacks INVOICE_TRAIL_LEDGER_ID="
    );
}

// proves I15.1
#[test]
fn adapters_built_only_in_main() {
    let inward: Vec<_> = rust_files("domain")
        .into_iter()
        .chain(rust_files("app"))
        .collect();
    let leaks = hits(&inward, &["adapters::", "adapters;", "HttpPort"]);
    assert!(
        leaks.is_empty(),
        "inner layers reach into adapters: {leaks:?}"
    );

    let outside: Vec<_> = rust_files("")
        .into_iter()
        .filter(|p| !p.ends_with("main.rs") && !p.to_string_lossy().contains("/adapters/"))
        .collect();
    let built = hits(&outside, &["HttpPort::", "HttpPort {", "HttpPort("]);
    assert!(built.is_empty(), "adapter built outside main: {built:?}");
}

// proves I15.3
#[test]
fn domain_has_no_io_or_async() {
    let found = hits(
        &rust_files("domain"),
        &[
            "async",
            "await",
            "std::fs",
            "std::net",
            "std::io",
            "tokio",
            "reqwest",
            "std::env",
            "SystemTime",
            "Instant",
        ],
    );
    assert!(found.is_empty(), "domain code does IO or async: {found:?}");
}
