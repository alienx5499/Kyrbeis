//! Crate docs state what header agreement does and does not show.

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

// proves MIR-6.2
#[test]
fn docs_say_agreement_is_two_websites_and_no_chain_check() {
    let d = docs();
    assert!(d.contains("two websites"), "{d}");
    assert!(d.contains("valid proof-of-work"), "{d}");
    assert!(d.contains("no check of the header chain"), "{d}");
}
