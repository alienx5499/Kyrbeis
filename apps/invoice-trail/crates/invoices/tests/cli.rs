//! Smoke tests for input files and the binary's configuration check (I12.1, I12.4, I13.3).
use invoices::adapters::input::{parse_credit_note_input, parse_invoice_input};
use std::process::Command;

const INVOICE: &str = r#"{
  "number": "INV-1", "date": "2025-06-10",
  "seller": {"gstin": "27CCCCC2222C1Z7", "name": "Seller"},
  "buyer": {"gstin": null, "name": "Buyer"},
  "place_of_supply": "27",
  "lines": [{"description": "Item", "hsn": "9983", "quantity": 3, "rate": "1000.50", "gst_bps": 1800}]
}"#;

#[test]
fn invoice_file_parses_with_rupee_strings() {
    let input = parse_invoice_input(INVOICE).expect("parses");
    assert_eq!(input.lines[0].rate.0, 100050);
    assert_eq!(input.number.as_str(), "INV-1");
}

#[test]
fn float_amount_in_file_is_rejected() {
    let bad = INVOICE.replace("\"1000.50\"", "1000.5");
    assert!(parse_invoice_input(&bad).is_err());
}

#[test]
fn credit_note_file_parses() {
    let text = r#"{"seller_gstin":"27CCCCC2222C1Z7","original_financial_year":2025,
        "number":"CN-1","date":"2025-07-01"}"#;
    let note = parse_credit_note_input(text).expect("parses");
    assert_eq!(note.original_fy.start_year(), 2025);
}

fn run(args: &[&str], env: &[(&str, &str)]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_invoices"))
        .env_clear()
        .envs(env.iter().copied())
        .args(args)
        .output()
        .expect("binary runs");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}

#[test]
fn missing_config_names_both_variables_and_exits_nonzero() {
    let (code, text) = run(&["issue", "missing.json"], &[]);
    assert_eq!(code, 2);
    assert!(text.contains("KYRBEIS_API_URL") && text.contains("KYRBEIS_API_TOKEN"));
}

#[test]
fn seed_without_ledger_id_says_to_create_business_first() {
    // Built at run time so the repository holds no token-looking value.
    let token = "t".repeat(24);
    let env = [
        ("KYRBEIS_API_URL", "http://127.0.0.1:9"),
        ("KYRBEIS_API_TOKEN", token.as_str()),
    ];
    let (code, text) = run(&["seed"], &env);
    assert_eq!(code, 2);
    assert!(text.contains("run `business create` first"));
    assert!(!text.contains(&token));
}
