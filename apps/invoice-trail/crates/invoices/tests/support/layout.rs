use invoices::app::port::Port;
use invoices::domain::fy::InvoiceDate;
use invoices::domain::gstin::{Gstin, StateCode};
use invoices::domain::ids::{index_id, invoice_id};
use invoices::domain::invoice::{InvoiceInput, Kind, LineInput};
use invoices::domain::money::{Bps, Paisa};
use invoices::domain::number::InvoiceNumber;

use crate::support::spy::Spy;

const SELLER: &str = "27AAAAA0000A1Z5";

pub fn seller() -> Gstin {
    Gstin::parse(SELLER).expect("fake gstin")
}

pub fn input(number: &str, date: &str) -> InvoiceInput {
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
            quantity: 3,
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
