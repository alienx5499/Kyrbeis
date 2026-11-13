//! Edits, cancellations and credit notes (requirements I3.1, I4.1, I5.1, I5.2, I5.4).
//!
//! API these tests fix for task 6.2 (design: "Money" credit note, "Error Handling"):
//!
//! ```text
//! domain::error::DomainError gains named variants:
//!     BlankReason, BlankEditor, NumberChanged, AlreadyCancelled, OriginalCancelled
//! domain::change::Change           pub fields: reason: String, editor: String
//! domain::change::Change::new(reason: &str, editor: &str) -> Result<Change, DomainError>
//!     Trims both. Blank (empty or whitespace-only) reason gives BlankReason; blank editor
//!     gives BlankEditor; reason is checked first. The stored values are the trimmed text.
//! domain::change::edit(&Invoice, InvoiceInput, &Change) -> Result<Invoice, DomainError>
//!     Rebuilds the invoice from the new input with `invoice::build`. A different number
//!     gives NumberChanged; a cancelled original gives AlreadyCancelled (checked first).
//!     The result has status Issued.
//! domain::change::cancel(&Invoice, &Change) -> Result<Invoice, DomainError>
//!     Same invoice with status Cancelled; a cancelled original gives AlreadyCancelled.
//! domain::credit_note::credit_note_of(&Invoice, InvoiceNumber, InvoiceDate)
//!     -> Result<Invoice, DomainError>
//!     Negates every line amount (taxable, cgst, sgst, igst) and every total of a built
//!     invoice; description, hsn, quantity, rate and gst_bps are kept. Result: kind
//!     CreditNote, the given number and date, status Issued, credit_note_of =
//!     Some(original number). A cancelled original gives OriginalCancelled.
//! ```
//!
//! There is no delete operation anywhere in the domain, so nothing is tested for it here;
//! `tests/structure.rs` covers that. Counterexample seeds are kept in
//! `tests/regressions/changes.txt`.
use invoices::domain::change::{Change, cancel, edit};
use invoices::domain::credit_note::credit_note_of;
use invoices::domain::error::DomainError;
use invoices::domain::fy::InvoiceDate;
use invoices::domain::gstin::{Gstin, StateCode};
use invoices::domain::invoice::{Invoice, InvoiceInput, Kind, LineInput, Status, build};
use invoices::domain::money::{Bps, Paisa};
use invoices::domain::number::InvoiceNumber;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/changes.txt",
        ))),
        ..ProptestConfig::with_cases(256)
    }
}

fn state(code: u8) -> StateCode {
    StateCode::parse(&format!("{code:02}")).expect("valid state code")
}

fn gstin_in(code: u8) -> Gstin {
    Gstin::parse(&format!("{code:02}AAAAA0000A1Z5")).expect("fake gstin")
}

fn number(text: &str) -> InvoiceNumber {
    InvoiceNumber::parse(text).expect("number")
}

fn date(text: &str) -> InvoiceDate {
    InvoiceDate::parse(text).expect("date")
}

fn line(quantity: u32, rate: i64, bps: u32) -> LineInput {
    LineInput {
        description: "Widget".to_owned(),
        hsn: "9983".to_owned(),
        quantity,
        rate: Paisa(rate),
        gst_bps: Bps(bps),
    }
}

fn input(seller: u8, supply: u8, num: &str, lines: Vec<LineInput>) -> InvoiceInput {
    InvoiceInput {
        kind: Kind::Invoice,
        number: number(num),
        date: date("2025-06-15"),
        seller_gstin: gstin_in(seller),
        seller_name: "Seller".to_owned(),
        buyer_gstin: None,
        buyer_name: "Buyer".to_owned(),
        place_of_supply: state(supply),
        lines,
        credit_note_of: None,
    }
}

fn issued() -> Invoice {
    build(input(27, 27, "INV/001", vec![line(3, 100_000, 1800)])).expect("build")
}

fn change() -> Change {
    Change::new("Fix quantity", "ca-reviewer").expect("valid change")
}

fn neg(p: Paisa) -> Paisa {
    Paisa(-p.0)
}

// proves I3
#[test]
fn change_rejects_blank_reason_or_editor() {
    assert_eq!(Change::new("", "ca").unwrap_err(), DomainError::BlankReason);
    assert_eq!(
        Change::new(" \t\n ", "ca").unwrap_err(),
        DomainError::BlankReason
    );
    assert_eq!(
        Change::new("typo", "").unwrap_err(),
        DomainError::BlankEditor
    );
    assert_eq!(
        Change::new("typo", "   ").unwrap_err(),
        DomainError::BlankEditor
    );
    let ok = Change::new("  typo  ", " ca ").expect("valid");
    assert_eq!(ok.reason, "typo");
    assert_eq!(ok.editor, "ca");
}

// proves I4
#[test]
fn invoice_number_immutable() {
    let original = issued();
    let renumbered = input(27, 27, "INV/002", vec![line(4, 100_000, 1800)]);
    assert_eq!(
        edit(&original, renumbered, &change()).unwrap_err(),
        DomainError::NumberChanged
    );
    // The same number with other content is a valid edit and keeps the number.
    let same = input(27, 27, "INV/001", vec![line(4, 100_000, 1800)]);
    let edited = edit(&original, same, &change()).expect("edit");
    assert_eq!(edited.number, original.number);
    assert_eq!(edited.lines[0].quantity, 4);
    assert_eq!(edited.status, Status::Issued);
}

// proves I5
#[test]
fn cancelled_invoice_not_editable() {
    let cancelled = cancel(&issued(), &change()).expect("cancel");
    assert_eq!(cancelled.status, Status::Cancelled);
    assert_eq!(cancelled.number, issued().number);
    assert_eq!(cancelled.totals, issued().totals);

    let again = input(27, 27, "INV/001", vec![line(4, 100_000, 1800)]);
    assert_eq!(
        edit(&cancelled, again, &change()).unwrap_err(),
        DomainError::AlreadyCancelled
    );
    assert_eq!(
        cancel(&cancelled, &change()).unwrap_err(),
        DomainError::AlreadyCancelled
    );
    // A credit note of a cancelled original is rejected too.
    assert_eq!(
        credit_note_of(&cancelled, number("CN/001"), date("2025-07-01")).unwrap_err(),
        DomainError::OriginalCancelled
    );
}

// proves I5
#[test]
fn credit_note_negative_paisa_exact() {
    // 3 x 1000.00 at 18% intra-state: taxable 300000, cgst 27000, sgst 27000, total 354000.
    let original = issued();
    let note = credit_note_of(&original, number("CN/001"), date("2025-07-01")).expect("note");
    assert_eq!(note.kind, Kind::CreditNote);
    assert_eq!(note.number, number("CN/001"));
    assert_eq!(note.date, date("2025-07-01"));
    assert_eq!(note.status, Status::Issued);
    assert_eq!(note.credit_note_of, Some(number("INV/001")));
    let l = &note.lines[0];
    assert_eq!(l.taxable, Paisa(-300_000));
    assert_eq!(l.cgst, Paisa(-27_000));
    assert_eq!(l.sgst, Paisa(-27_000));
    assert_eq!(l.igst, Paisa(0));
    assert_eq!(l.rate, Paisa(100_000)); // inputs are kept; only computed amounts flip
    assert_eq!(l.quantity, 3);
    assert_eq!(note.totals.taxable, Paisa(-300_000));
    assert_eq!(note.totals.total, Paisa(-354_000));

    // Half-paisa rounding is mirrored, not redone: 1.5 paisa rounds to +2, so the note has -2.
    let odd = build(input(27, 29, "INV/009", vec![line(3, 50, 100)])).expect("build");
    assert_eq!(odd.lines[0].igst, Paisa(2));
    let odd_note = credit_note_of(&odd, number("CN/009"), date("2025-07-01")).expect("note");
    assert_eq!(odd_note.lines[0].igst, Paisa(-2));
    assert_eq!(odd_note.totals.total, Paisa(-152));
}

fn line_strategy() -> impl Strategy<Value = LineInput> {
    (1u32..=1000, 0i64..=1_000_000_000, 0u32..=2800).prop_map(|(q, r, b)| line(q, r, b))
}

proptest! {
    #![proptest_config(config())]

    // Feature: invoice-trail, Property 3: Credit note mirrors the original
    // proves I5
    #[test]
    fn credit_note_mirrors_the_original(
        seller in 1u8..=38,
        supply in 1u8..=38,
        lines in proptest::collection::vec(line_strategy(), 1..=6),
    ) {
        let original = build(input(seller, supply, "INV/100", lines)).expect("build");
        let note = credit_note_of(&original, number("CN/100"), date("2025-08-01"))
            .expect("credit note");
        prop_assert_eq!(note.kind, Kind::CreditNote);
        prop_assert_eq!(note.status, Status::Issued);
        prop_assert_eq!(note.credit_note_of.clone(), Some(original.number.clone()));
        prop_assert_eq!(note.lines.len(), original.lines.len());
        for (n, o) in note.lines.iter().zip(&original.lines) {
            prop_assert_eq!(n.taxable, neg(o.taxable));
            prop_assert_eq!(n.cgst, neg(o.cgst));
            prop_assert_eq!(n.sgst, neg(o.sgst));
            prop_assert_eq!(n.igst, neg(o.igst));
            prop_assert_eq!(&n.description, &o.description);
            prop_assert_eq!(n.quantity, o.quantity);
            prop_assert_eq!(n.rate, o.rate);
        }
        prop_assert_eq!(note.totals.taxable, neg(original.totals.taxable));
        prop_assert_eq!(note.totals.cgst, neg(original.totals.cgst));
        prop_assert_eq!(note.totals.sgst, neg(original.totals.sgst));
        prop_assert_eq!(note.totals.igst, neg(original.totals.igst));
        prop_assert_eq!(note.totals.total, neg(original.totals.total));
    }
}
