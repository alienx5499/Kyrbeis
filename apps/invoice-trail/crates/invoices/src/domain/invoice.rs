//! Invoice values and the build step that computes lines and totals in integer paisa.
use super::error::DomainError;
use super::fy::InvoiceDate;
use super::gstin::{Gstin, StateCode};
use super::money::{Bps, Paisa};
use super::number::InvoiceNumber;
use super::tax::div_round_half_up;

/// Amounts of this many paisa or more (either sign) are rejected.
const LIMIT: i128 = 1 << 53;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Invoice,
    CreditNote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Issued,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LineInput {
    pub description: String,
    pub hsn: String,
    pub quantity: u32,
    pub rate: Paisa,
    pub gst_bps: Bps,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InvoiceInput {
    pub kind: Kind,
    pub number: InvoiceNumber,
    pub date: InvoiceDate,
    pub seller_gstin: Gstin,
    pub seller_name: String,
    pub buyer_gstin: Option<Gstin>,
    pub buyer_name: String,
    pub place_of_supply: StateCode,
    pub lines: Vec<LineInput>,
    pub credit_note_of: Option<InvoiceNumber>,
}

/// One computed line: the input fields plus taxable value and tax heads.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub description: String,
    pub hsn: String,
    pub quantity: u32,
    pub rate: Paisa,
    pub gst_bps: Bps,
    pub taxable: Paisa,
    pub cgst: Paisa,
    pub sgst: Paisa,
    pub igst: Paisa,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Totals {
    pub taxable: Paisa,
    pub cgst: Paisa,
    pub sgst: Paisa,
    pub igst: Paisa,
    pub total: Paisa,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Invoice {
    pub kind: Kind,
    pub number: InvoiceNumber,
    pub date: InvoiceDate,
    pub seller_gstin: Gstin,
    pub seller_name: String,
    pub buyer_gstin: Option<Gstin>,
    pub buyer_name: String,
    pub place_of_supply: StateCode,
    pub lines: Vec<Line>,
    pub totals: Totals,
    pub status: Status,
    pub credit_note_of: Option<InvoiceNumber>,
}

fn paisa(value: i128) -> Result<Paisa, DomainError> {
    if value.abs() >= LIMIT {
        return Err(DomainError::AmountOutOfRange);
    }
    i64::try_from(value)
        .map(Paisa)
        .map_err(|_| DomainError::AmountOutOfRange)
}

fn build_line(input: LineInput, intra: bool) -> Result<Line, DomainError> {
    let taxable = i128::from(input.quantity) * i128::from(input.rate.0);
    let scaled = taxable * i128::from(input.gst_bps.0);
    let (cgst, sgst, igst) = if intra {
        let half = div_round_half_up(scaled, 20_000);
        (half, half, 0)
    } else {
        (0, 0, div_round_half_up(scaled, 10_000))
    };
    Ok(Line {
        description: input.description,
        hsn: input.hsn,
        quantity: input.quantity,
        rate: input.rate,
        gst_bps: input.gst_bps,
        taxable: paisa(taxable)?,
        cgst: paisa(cgst)?,
        sgst: paisa(sgst)?,
        igst: paisa(igst)?,
    })
}

fn sum(lines: &[Line], field: fn(&Line) -> Paisa) -> i128 {
    lines.iter().map(|l| i128::from(field(l).0)).sum()
}

fn totals(lines: &[Line]) -> Result<Totals, DomainError> {
    let taxable = sum(lines, |l| l.taxable);
    let cgst = sum(lines, |l| l.cgst);
    let sgst = sum(lines, |l| l.sgst);
    let igst = sum(lines, |l| l.igst);
    Ok(Totals {
        taxable: paisa(taxable)?,
        cgst: paisa(cgst)?,
        sgst: paisa(sgst)?,
        igst: paisa(igst)?,
        total: paisa(taxable + cgst + sgst + igst)?,
    })
}

/// Compute every line and the totals. Intra-state supply splits CGST and SGST; inter-state uses IGST.
pub fn build(input: InvoiceInput) -> Result<Invoice, DomainError> {
    let intra = input.seller_gstin.state_code() == input.place_of_supply;
    let lines = input
        .lines
        .into_iter()
        .map(|l| build_line(l, intra))
        .collect::<Result<Vec<_>, _>>()?;
    let totals = totals(&lines)?;
    Ok(Invoice {
        kind: input.kind,
        number: input.number,
        date: input.date,
        seller_gstin: input.seller_gstin,
        seller_name: input.seller_name,
        buyer_gstin: input.buyer_gstin,
        buyer_name: input.buyer_name,
        place_of_supply: input.place_of_supply,
        lines,
        totals,
        status: Status::Issued,
        credit_note_of: input.credit_note_of,
    })
}
