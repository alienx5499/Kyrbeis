//! Path redaction examples. Requirements W4.1, W4.2, W4.3, W4.5.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use witness::adapters::redact_path::redact_path;
use witness::domain::PathField;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// A unique, empty temp directory (no extra crates needed).
fn unique_dir(label: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir =
        std::env::temp_dir().join(format!("witness-redact-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

struct Case {
    raw: String,
    expected: String,
    setup: Option<String>,
}

/// The directory a `symlink_outside` case links to: a sibling of the repo root.
fn outside_of(root: &Path) -> PathBuf {
    PathBuf::from(format!("{}-out", root.display()))
}

/// Applies a case's optional `setup` inside the temporary repo.
fn prepare(root: &Path, case: &Case) {
    match case.setup.as_deref() {
        None => {}
        Some("symlink_outside") => {
            let outside = outside_of(root);
            fs::create_dir_all(&outside).expect("create outside dir");
            let link = root.join("link-out");
            if link.symlink_metadata().is_err() {
                #[cfg(unix)]
                std::os::unix::fs::symlink(&outside, &link).expect("create symlink");
            }
        }
        Some(other) => panic!("unknown setup {other}"),
    }
}

fn cleanup(root: &Path) {
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir_all(outside_of(root));
}

fn want_of(expected: &str) -> PathField {
    match expected {
        "Redacted" => PathField::Redacted,
        "OutsideRepo" => PathField::OutsideRepo,
        other => panic!("not a state: {other}"),
    }
}

fn shared_cases() -> Vec<Case> {
    let text = include_str!("fixtures/redaction_cases.json");
    let value: serde_json::Value = serde_json::from_str(text).expect("fixture is JSON");
    value
        .as_array()
        .expect("fixture is an array")
        .iter()
        .map(|c| Case {
            raw: c["raw"].as_str().expect("raw").to_string(),
            expected: c["expected"].as_str().expect("expected").to_string(),
            setup: c["setup"].as_str().map(str::to_string),
        })
        .collect()
}

fn shared_case_check(expected: &str, check: impl Fn(&Case, PathField)) {
    let root = unique_dir("repo");
    for case in shared_cases().iter().filter(|c| c.expected == expected) {
        prepare(&root, case);
        check(case, redact_path(&case.raw, &root));
    }
    cleanup(&root);
}

// proves T2.3, T2.4
#[test]
fn hook_and_rust_agree_on_shared_cases() {
    let root = unique_dir("agree");
    let cases = shared_cases();
    for raw in ["link-out/notes.txt", "src\\main.rs", "..foo", "config/.ENV"] {
        assert!(cases.iter().any(|c| c.raw == raw), "fixture lacks {raw}");
    }
    for case in &cases {
        prepare(&root, case);
        let got = redact_path(&case.raw, &root);
        match case.expected.as_str() {
            "Repo" => assert_eq!(got, PathField::Repo(case.raw.clone()), "{}", case.raw),
            state => assert_eq!(got, want_of(state), "{}", case.raw),
        }
    }
    cleanup(&root);
}

// proves W4.1
#[test]
fn repo_path_kept_in_clear() {
    let cases = shared_cases();
    assert!(cases.iter().any(|c| c.expected == "Repo"));
    shared_case_check("Repo", |case, got| match got {
        PathField::Repo(relative) => {
            assert_eq!(relative, case.raw, "relative form of {}", case.raw);
            assert!(!relative.starts_with('/'), "leading slash in {relative}");
            assert!(
                !relative.split('/').any(|seg| seg == ".."),
                "'..' segment in {relative}"
            );
        }
        other => panic!("{} should be kept in clear, got {other:?}", case.raw),
    });
}

// proves W4.2, W4.3
#[test]
fn path_traversal_is_redacted() {
    let root = unique_dir("root");
    let outside = unique_dir("outside");

    // Traversal out of the repo.
    let traversal = "../../.ssh/id_ed25519";
    let got = redact_path(traversal, &root);
    assert!(matches!(got, PathField::OutsideRepo));
    assert_no_leak(&got, &["id_ed25519", ".ssh"]);

    // Absolute `.env` path outside the repo.
    let env_file = outside.join(".env");
    fs::write(&env_file, "FAKE=1\n").expect("write fake env");
    let abs = env_file.to_string_lossy().into_owned();
    let got = redact_path(&abs, &root);
    assert!(matches!(got, PathField::Redacted), "secret name wins");
    let outside_name = outside.file_name().unwrap().to_string_lossy().into_owned();
    assert_no_leak(&got, &[&outside_name, ".env"]);

    // Symlink inside the repo pointing into a folder outside it.
    #[cfg(unix)]
    {
        let target = outside.join("notes.txt");
        fs::write(&target, "fake\n").expect("write target");
        let link = root.join("linked-notes.txt");
        std::os::unix::fs::symlink(&target, &link).expect("create symlink");
        let got = redact_path("linked-notes.txt", &root);
        assert!(matches!(got, PathField::OutsideRepo));
        assert_no_leak(&got, &["linked-notes", &outside_name, "notes.txt"]);

        let dir_link = root.join("linked-dir");
        std::os::unix::fs::symlink(&outside, &dir_link).expect("create dir symlink");
        let got = redact_path("linked-dir/notes.txt", &root);
        assert!(matches!(got, PathField::OutsideRepo));
    }

    for (expected, want) in [
        ("Redacted", PathField::Redacted),
        ("OutsideRepo", PathField::OutsideRepo),
    ] {
        for case in shared_cases().iter().filter(|c| c.expected == expected) {
            prepare(&root, case);
            assert_eq!(redact_path(&case.raw, &root), want, "{}", case.raw);
        }
    }

    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
}

// proves W4.2
#[test]
fn secret_file_names_redacted() {
    let root = unique_dir("secrets");
    fs::create_dir_all(root.join("config")).unwrap();
    fs::create_dir_all(root.join("a")).unwrap();
    for name in [
        ".env",
        "config/.env.local",
        "a/b.pem",
        "k.key",
        ".env.production",
    ] {
        // Present or absent on disk, a secret file name is redacted.
        let got = redact_path(name, &root);
        assert!(matches!(got, PathField::Redacted), "{name} not redacted");
        assert_no_leak(&got, &[".env", "b.pem", "k.key", "config"]);
    }
    fs::write(root.join(".env"), "FAKE=1\n").unwrap();
    assert!(matches!(redact_path(".env", &root), PathField::Redacted));

    // Absolute path inside the repo with a secret name is still redacted.
    let inside_abs = root.join("a").join("b.pem");
    let got = redact_path(&inside_abs.to_string_lossy(), &root);
    assert!(matches!(got, PathField::Redacted));

    // Similar but non-secret names stay in clear.
    for name in ["src/env.rs", "notes/keyboard.md"] {
        assert!(
            matches!(redact_path(name, &root), PathField::Repo(_)),
            "{name}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

/// No fragment of the raw input may appear in the rendered result.
fn assert_no_leak(got: &PathField, fragments: &[&str]) {
    let rendered = match got {
        PathField::Repo(s) => s.clone(),
        other => format!("{other:?}"),
    };
    for f in fragments {
        assert!(!rendered.contains(f), "result leaks {f:?}: {rendered}");
    }
}
