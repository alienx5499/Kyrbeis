//! Crate docs hold the honest-claims sentences. proves ANC-17

use std::fs;

fn crate_docs() -> String {
    let path = format!("{}/src/lib.rs", env!("CARGO_MANIFEST_DIR"));
    let source = fs::read_to_string(path).expect("read src/lib.rs");
    let joined: Vec<&str> = source
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("//!"))
        .collect();
    joined
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn assert_has(sentence: &str) {
    let docs = crate_docs();
    assert!(docs.contains(sentence), "crate docs lack: {sentence}");
}

#[test]
fn confirmed_anchor_means_detected_rewrite() {
    // proves ANC-17.1
    assert_has("Once an anchor is confirmed, history cannot be rewritten without being detected.");
}

#[test]
fn pending_anchor_gives_no_protection() {
    // proves ANC-17.1
    assert_has("A pending anchor gives no such protection.");
}

#[test]
fn detects_does_not_prevent() {
    // proves ANC-17.2
    assert_has("Kyrbeis detects tampering; it does not prevent it.");
}

#[test]
fn confirmation_depends_on_headers_port() {
    // proves ANC-17.3
    assert_has(
        "Confirmation depends on the Headers_Port (`BitcoinHeaders`), whose real sources come later.",
    );
}

#[test]
fn uses_workspace_vocabulary() {
    // proves ANC-17.3
    for term in ["digest", "anchor height", "protection window"] {
        assert_has(term);
    }
}

#[test]
fn documents_poll_limit_backlog_limit() {
    // proves ANC-17.3
    assert_has(
        "Requested anchors stay unacknowledged, so a backlog held back by the submission gap can fill the `poll_limit` window.",
    );
}
