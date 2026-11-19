//! Shared invoice fixtures for command tests. GSTIN values are fake.
use invoices::app::fake::Calls;
use invoices::app::port::{Port, Write};
use invoices::domain::fy::InvoiceDate;
use invoices::domain::gstin::{Gstin, StateCode};
use invoices::domain::ids::{index_id, invoice_id};
use invoices::domain::invoice::{InvoiceInput, Kind, LineInput};
use invoices::domain::money::{Bps, Paisa};
use invoices::domain::number::InvoiceNumber;

use super::spy::Spy;

pub fn seller() -> Gstin {
    Gstin::parse("27AAAAA0000A1Z5").expect("fake gstin")
}

/// An invoice input with one line of `quantity` widgets at 1000.00, 18% GST.
pub fn input(number: &str, date: &str, quantity: u32) -> InvoiceInput {
    InvoiceInput {
        kind: Kind::Invoice,
        number: InvoiceNumber::parse(number).expect("number"),
        date: InvoiceDate::parse(date).expect("date"),
        seller_gstin: seller(),
        seller_name: "Seller".to_owned(),
        buyer_gstin: None,
        buyer_name: "Buyer".to_owned(),
        place_of_supply: StateCode::parse("27").expect("state"),
        lines: vec![LineInput {
            description: "Widget".to_owned(),
            hsn: "9983".to_owned(),
            quantity,
            rate: Paisa(100_000),
            gst_bps: Bps(1800),
        }],
        credit_note_of: None,
    }
}

/// A Spy whose two tables exist, as after `business create`.
pub async fn ready() -> Spy {
    let spy = Spy::default();
    spy.create_table("fake-ledger", "invoices")
        .await
        .expect("table");
    spy.create_table("fake-ledger", "index")
        .await
        .expect("table");
    spy
}

pub fn id_of(number: &str, date: &str) -> String {
    let date = InvoiceDate::parse(date).expect("date");
    invoice_id(
        &seller(),
        date.financial_year(),
        &InvoiceNumber::parse(number).expect("n"),
    )
}

pub fn index_of(date: &str) -> String {
    index_id(InvoiceDate::parse(date).expect("date").financial_year())
}

pub fn delta(after: Calls, before: Calls) -> (usize, usize, usize) {
    (
        after.total() - before.total(),
        after.read - before.read,
        after.commit - before.commit,
    )
}

/// Nothing reached the journal since `(calls, journal)` was taken.
pub fn assert_nothing_written(spy: &Spy, before: Calls, journal: usize) {
    assert_eq!(spy.calls().writes(), before.writes(), "no write call");
    assert_eq!(spy.inner.journal_len(), journal, "journal unchanged");
}

pub fn date_of(text: &str) -> InvoiceDate {
    InvoiceDate::parse(text).expect("date")
}

pub fn number_of(text: &str) -> InvoiceNumber {
    InvoiceNumber::parse(text).expect("number")
}

pub async fn stored_version(spy: &impl Port, table: &str, id: &str) -> u64 {
    spy.read(table, id)
        .await
        .expect("read")
        .expect("exists")
        .version
}

/// Bump a document's version with a foreign write, as another writer would.
pub async fn bump(spy: &Spy, table: &str, id: &str) {
    let stored = spy.read(table, id).await.expect("read").expect("exists");
    let write = Write {
        table: table.to_owned(),
        document_id: id.to_owned(),
        data: stored.data,
        actor: "rival".to_owned(),
        reason: "concurrent".to_owned(),
        expected_version: Some(stored.version),
    };
    spy.commit(vec![write]).await.expect("bump");
}
