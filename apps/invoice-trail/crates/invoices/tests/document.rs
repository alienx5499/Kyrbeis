//! S7: the JSON document layout lives in an adapter, not in the domain.
use crate::support::fixtures::{date_of, input};
use crate::support::layers::{hits, rust_files, src_dir};
use crate::support::scan::{read, rel};
use invoices::adapters::document::{index_document, to_value};
use invoices::domain::gstin::Gstin;
use invoices::domain::index::{Index, IndexEntry};
use invoices::domain::invoice::{Invoice, Kind, Status, build};
use invoices::domain::money::Paisa;
use invoices::domain::number::InvoiceNumber;
use std::path::PathBuf;

// proves S7.1, S7.2
#[test]
fn invoice_domain_has_no_serde_json() {
    let json_rs: PathBuf = src_dir().join("domain").join("json.rs");
    assert!(
        !json_rs.exists(),
        "{} must move to adapters/document.rs",
        rel(&json_rs)
    );
    let found = hits(&rust_files("domain"), &["serde_json"]);
    assert!(found.is_empty(), "serde_json in domain/: {found:#?}");
}

fn sample_invoices() -> (Invoice, Invoice, Invoice) {
    let issued = build(input("INV/001", "2025-06-15", 3)).expect("invoice");
    let mut with_buyer = input("INV/002", "2025-06-16", 2);
    with_buyer.buyer_gstin = Some(Gstin::parse("29AAAAA0000A1Z5").expect("fake gstin"));
    with_buyer.place_of_supply = invoices::domain::gstin::StateCode::parse("29").expect("state");
    let mut cancelled = build(with_buyer).expect("inter-state invoice");
    cancelled.status = Status::Cancelled;
    let mut note = build(input("CN/001", "2025-06-17", 1)).expect("credit note");
    note.kind = Kind::CreditNote;
    note.credit_note_of = Some(InvoiceNumber::parse("INV/001").expect("number"));
    (issued, cancelled, note)
}

fn sample_index() -> Index {
    let mut index = Index::new(date_of("2025-06-15").financial_year());
    for (n, status, kind, total) in [
        ("INV/001", "issued", "invoice", 354_000),
        ("CN/001", "issued", "credit_note", 118_000),
    ] {
        index
            .push(IndexEntry {
                invoice_id: format!("id-{n}"),
                number: n.to_owned(),
                date: "2025-06-15".to_owned(),
                buyer: "Buyer".to_owned(),
                total: Paisa(total),
                status: status.to_owned(),
                kind: kind.to_owned(),
            })
            .expect("push");
    }
    index
}

fn render() -> String {
    let (issued, cancelled, note) = sample_invoices();
    let all = serde_json::json!({
        "issued": to_value(&issued),
        "cancelled": to_value(&cancelled),
        "credit_note": to_value(&note),
        "index": index_document(&sample_index()),
    });
    serde_json::to_string_pretty(&all).expect("text") + "\n"
}

// proves S7.4
#[test]
fn document_bytes_unchanged() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/document_golden.json");
    assert_eq!(
        render(),
        read(&path),
        "document bytes drifted from the golden"
    );
}

/// A stored invoice our own code cannot read is our fault, never "the ledger rejected".
#[test]
fn undecodable_stored_invoice_is_a_malformed_document_error() {
    use invoices::app::error::AppError;
    use invoices::app::port::Stored;
    use invoices::app::stored::decode;
    let bad = Stored {
        version: 0,
        seq: 0,
        data: serde_json::json!({"kind": "invoice"}),
    };
    let e = decode(&bad).unwrap_err();
    assert_eq!(e, AppError::MalformedDocument);
    assert!(!e.to_string().contains("ledger"), "{e}");
}
