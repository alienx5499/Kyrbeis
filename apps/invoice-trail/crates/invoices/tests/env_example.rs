//! `.env.example` lists the ledger id with an empty value and holds no values at all.
use crate::support::scan::read;
use std::path::Path;

fn env_example() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.env.example");
    read(&path)
}

// proves I13.2
#[test]
fn ledger_id_line_is_present_and_empty() {
    assert!(
        env_example()
            .lines()
            .any(|l| l == "INVOICE_TRAIL_LEDGER_ID="),
        ".env.example lacks the line INVOICE_TRAIL_LEDGER_ID= with an empty value"
    );
}

// proves I13.2
#[test]
fn no_line_has_a_value() {
    let with_value: Vec<String> = env_example()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .filter(|l| l.split_once('=').is_none_or(|(_, v)| !v.trim().is_empty()))
        .map(str::to_string)
        .collect();
    assert!(
        with_value.is_empty(),
        ".env.example lines with a value or no `=`: {with_value:?}"
    );
}
