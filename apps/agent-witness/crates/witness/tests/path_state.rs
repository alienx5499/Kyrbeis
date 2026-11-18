//! Path states: no file, outside the repo, redacted. Requirements H12.1, H12.2.
use std::fs;
use std::path::PathBuf;
use witness::adapters::line_json::parse_line;
use witness::adapters::redact_path::redact_path;
use witness::adapters::wire::action_data;
use witness::domain::PathField;

use crate::support::adapter::{A1, record};

const H: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const AT: &str = "2026-10-31T23:59:59Z";

fn line(extra: serde_json::Value) -> String {
    let mut v = serde_json::json!({
        "tool": "Read", "input_sha256": H, "output_sha256": H, "at": AT,
    });
    for (k, val) in extra.as_object().expect("object") {
        v[k] = val.clone();
    }
    v.to_string()
}

fn path_of(extra: serde_json::Value) -> PathField {
    parse_line(&line(extra))
        .expect("valid line")
        .into_action()
        .path
}

fn temp_root(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("witness-pstate-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn stored(path: PathField) -> serde_json::Value {
    action_data(&record(A1, "Read", path))
}

// proves H12.1
#[test]
fn missing_path_is_no_file() {
    assert_eq!(path_of(serde_json::json!({})), PathField::NoFile);
    assert_eq!(
        path_of(serde_json::json!({"path": null})),
        PathField::NoFile
    );
    assert_eq!(
        path_of(serde_json::json!({"path": null, "path_state": "no_file"})),
        PathField::NoFile
    );
    let d = stored(PathField::NoFile);
    assert!(d["path"].is_null());
    assert_eq!(d["path_state"], "no_file");
}

// proves H12.1
#[test]
fn outside_path_is_kept_only_as_hash() {
    let root = temp_root("root");
    let outside = temp_root("outside");
    fs::write(outside.join("notes.txt"), "x").unwrap();
    let abs = outside.join("notes.txt").to_string_lossy().into_owned();
    let mut raws = vec![abs, "../outside-name.txt".to_string(), "/etc/passwd".into()];
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, root.join("link-out")).unwrap();
        raws.push("link-out/notes.txt".to_string());
    }
    for raw in &raws {
        let got = redact_path(raw, &root);
        assert_eq!(got, PathField::OutsideRepo, "{raw}");
        let text = stored(got).to_string();
        assert!(text.contains(r#""path":null"#), "{text}");
        assert!(text.contains(r#""path_state":"outside_repo""#), "{text}");
        assert!(text.contains(&"a".repeat(64)), "args_hash kept: {text}");
        for part in raw.split('/').filter(|p| p.len() > 3) {
            assert!(!text.contains(part), "{part} leaked in {text}");
        }
    }
    assert_eq!(redact_path(".env", &root), PathField::Redacted);
    let red = stored(PathField::Redacted);
    assert!(red["path"].is_null());
    assert_eq!(red["path_state"], "redacted");
    let repo = stored(PathField::Repo("src/a.rs".into()));
    assert_eq!(repo["path"], "src/a.rs");
    assert!(repo.get("path_state").is_none());
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
}

// proves H12.2
#[test]
fn old_redacted_row_reads_as_redacted() {
    let marked = serde_json::json!({"path": "[redacted]"});
    assert_eq!(path_of(marked), PathField::Redacted);
    let state = |s: &str| serde_json::json!({"path": null, "path_state": s});
    assert_eq!(path_of(state("redacted")), PathField::Redacted);
    assert_eq!(path_of(state("outside_repo")), PathField::OutsideRepo);
    let repo = serde_json::json!({"path": "src/a.rs", "path_state": "no_file"});
    assert_eq!(path_of(repo), PathField::Repo("src/a.rs".into()));
}
