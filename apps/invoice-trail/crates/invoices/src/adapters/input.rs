//! Reads input JSON files into domain inputs. Amounts are rupee strings; no floats (I6, I12.1).
use std::fmt;
use std::path::Path;

use serde::Deserialize;

use crate::domain::error::DomainError;
use crate::domain::fy::{FinancialYear, InvoiceDate};
use crate::domain::gstin::{Gstin, StateCode};
use crate::domain::invoice::{InvoiceInput, Kind, LineInput};
use crate::domain::money::{Bps, Paisa};
use crate::domain::number::InvoiceNumber;

/// Why an input file could not be turned into a domain input.
#[derive(Debug)]
pub enum InputError {
    /// The file could not be read.
    Unreadable,
    /// The text is not JSON of the expected shape (for example a float where an integer is due).
    Shape(String),
    /// A value was rejected by the domain.
    Domain(DomainError),
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable => f.write_str("the input file could not be read"),
            Self::Shape(why) => write!(f, "the input file is malformed: {why}"),
            Self::Domain(e) => write!(f, "the input file holds an invalid value: {e}"),
        }
    }
}

impl std::error::Error for InputError {}

impl From<DomainError> for InputError {
    fn from(e: DomainError) -> Self {
        Self::Domain(e)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SellerFile {
    gstin: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuyerFile {
    gstin: Option<String>,
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LineFile {
    description: String,
    hsn: String,
    quantity: u32,
    /// Rupees as text, for example "1234.50".
    rate: String,
    gst_bps: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InvoiceFile {
    number: String,
    date: String,
    seller: SellerFile,
    buyer: BuyerFile,
    place_of_supply: String,
    lines: Vec<LineFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreditNoteFile {
    seller_gstin: String,
    original_financial_year: u16,
    number: String,
    date: String,
}

/// The values a credit-note file holds. The original is named on the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditNoteInput {
    pub seller_gstin: Gstin,
    pub original_fy: FinancialYear,
    pub number: InvoiceNumber,
    pub date: InvoiceDate,
}

fn shape(e: serde_json::Error) -> InputError {
    InputError::Shape(e.to_string())
}

/// The financial year that starts in April of `start_year`.
pub fn financial_year_from_start(start_year: u16) -> Result<FinancialYear, DomainError> {
    Ok(InvoiceDate::parse(&format!("{start_year:04}-04-01"))?.financial_year())
}

/// Parse the text of an invoice file (used by `issue` and `edit`).
pub fn parse_invoice_input(text: &str) -> Result<InvoiceInput, InputError> {
    let file: InvoiceFile = serde_json::from_str(text).map_err(shape)?;
    let lines = file
        .lines
        .iter()
        .map(|l| {
            Ok(LineInput {
                description: l.description.clone(),
                hsn: l.hsn.clone(),
                quantity: l.quantity,
                rate: Paisa::parse_rupees(&l.rate)?,
                gst_bps: Bps(l.gst_bps),
            })
        })
        .collect::<Result<Vec<_>, DomainError>>()?;
    Ok(InvoiceInput {
        kind: Kind::Invoice,
        number: InvoiceNumber::parse(&file.number)?,
        date: InvoiceDate::parse(&file.date)?,
        seller_gstin: Gstin::parse(&file.seller.gstin)?,
        seller_name: file.seller.name,
        buyer_gstin: Gstin::parse_optional(file.buyer.gstin.as_deref())?,
        buyer_name: file.buyer.name,
        place_of_supply: StateCode::parse(&file.place_of_supply)?,
        lines,
        credit_note_of: None,
    })
}

/// Parse the text of a credit-note file.
pub fn parse_credit_note_input(text: &str) -> Result<CreditNoteInput, InputError> {
    let file: CreditNoteFile = serde_json::from_str(text).map_err(shape)?;
    Ok(CreditNoteInput {
        seller_gstin: Gstin::parse(&file.seller_gstin)?,
        original_fy: financial_year_from_start(file.original_financial_year)?,
        number: InvoiceNumber::parse(&file.number)?,
        date: InvoiceDate::parse(&file.date)?,
    })
}

/// Read and parse an invoice file.
pub fn read_invoice_file(path: &Path) -> Result<InvoiceInput, InputError> {
    let text = std::fs::read_to_string(path).map_err(|_| InputError::Unreadable)?;
    parse_invoice_input(&text)
}

/// Read and parse a credit-note file.
pub fn read_credit_note_file(path: &Path) -> Result<CreditNoteInput, InputError> {
    let text = std::fs::read_to_string(path).map_err(|_| InputError::Unreadable)?;
    parse_credit_note_input(&text)
}
