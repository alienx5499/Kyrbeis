//! Demo data for `seed`: one fake business, one Financial_Year (2025-26), fixed numbers and dates.
//! The GSTIN is fake and no name is real (I12.2).
use crate::domain::error::DomainError;
use crate::domain::fy::InvoiceDate;
use crate::domain::gstin::{Gstin, StateCode};
use crate::domain::invoice::{InvoiceInput, Kind, LineInput};
use crate::domain::money::{Bps, Paisa};
use crate::domain::number::InvoiceNumber;

/// A date inside the demo Financial_Year; the credit note carries it.
pub const DEMO_DATE: &str = "2025-06-30";
/// The invoice that phase 2 edits.
pub const EDIT_NUMBER: &str = "DEMO/002";
/// The invoice that phase 2 cancels.
pub const CANCEL_NUMBER: &str = "DEMO/004";
/// The credit note issued in phase 2, against the edited invoice.
pub const CREDIT_NOTE_NUMBER: &str = "DEMO/CN-001";

const SELLER_GSTIN: &str = "27AAAAA0000A1Z5";
const SELLER_NAME: &str = "Demo Traders";

/// (number, date, buyer, quantity) of every phase 1 invoice.
const INVOICES: [(&str, &str, &str, u32); 6] = [
    ("DEMO/001", "2025-06-02", "Sample Buyer One", 3),
    (EDIT_NUMBER, "2025-06-09", "Sample Buyer Two", 5),
    ("DEMO/003", "2025-06-13", "Sample Buyer Three", 2),
    (CANCEL_NUMBER, "2025-06-18", "Sample Buyer Four", 4),
    ("DEMO/005", "2025-06-24", "Sample Buyer One", 1),
    ("DEMO/006", "2025-06-27", "Sample Buyer Five", 6),
];

/// Quantity of the edited invoice after phase 2.
const EDITED_QUANTITY: u32 = 4;

fn input(
    number: &str,
    date: &str,
    buyer: &str,
    quantity: u32,
) -> Result<InvoiceInput, DomainError> {
    Ok(InvoiceInput {
        kind: Kind::Invoice,
        number: InvoiceNumber::parse(number)?,
        date: InvoiceDate::parse(date)?,
        seller_gstin: Gstin::parse(SELLER_GSTIN)?,
        seller_name: SELLER_NAME.to_owned(),
        buyer_gstin: None,
        buyer_name: buyer.to_owned(),
        place_of_supply: StateCode::parse("27")?,
        lines: vec![LineInput {
            description: "Demo widget".to_owned(),
            hsn: "9983".to_owned(),
            quantity,
            rate: Paisa(100_000),
            gst_bps: Bps(1800),
        }],
        credit_note_of: None,
    })
}

/// The inputs of phase 1, in issue order.
pub fn phase_one_inputs() -> Result<Vec<InvoiceInput>, DomainError> {
    INVOICES
        .iter()
        .map(|&(n, d, b, q)| input(n, d, b, q))
        .collect()
}

/// The corrected input of the edited invoice.
pub fn edited_input() -> Result<InvoiceInput, DomainError> {
    let &(n, d, b, _) = INVOICES
        .iter()
        .find(|row| row.0 == EDIT_NUMBER)
        .ok_or(DomainError::BadInvoiceNumber)?;
    input(n, d, b, EDITED_QUANTITY)
}

/// Reason and editor recorded on the edit.
pub const EDIT_NOTE: (&str, &str) = ("quantity corrected after delivery", "demo accountant");
/// Reason and editor recorded on the cancellation.
pub const CANCEL_NOTE: (&str, &str) = ("order withdrawn by buyer", "demo accountant");
