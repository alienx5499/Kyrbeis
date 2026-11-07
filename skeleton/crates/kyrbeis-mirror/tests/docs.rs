//! Crate docs state what the public mirror does and does not provide.

const LIB: &str = include_str!("../src/lib.rs");

fn docs() -> String {
    LIB.lines()
        .filter_map(|l| l.strip_prefix("//!"))
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

// proves MIR-6.1
#[test]
fn docs_say_detects_and_does_not_prevent() {
    let d = docs();
    assert!(d.contains("detects"), "{d}");
    assert!(d.contains("does not prevent"), "{d}");
    assert!(d.contains("without being detected"), "{d}");
}

// proves MIR-6.3
#[test]
fn docs_say_mirror_helps_only_while_another_party_keeps_history() {
    let d = docs();
    assert!(d.contains("deleted digests"), "{d}");
    assert!(d.contains("other than the operator"), "{d}");
    assert!(d.contains("only while"), "{d}");
}
