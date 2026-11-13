//! Credit notes: the exact negation of a built invoice, never a recomputation.
use super::error::DomainError;
use super::fy::InvoiceDate;
use super::invoice::{Invoice, Kind, Line, Status, Totals};
use super::money::Paisa;
use super::number::InvoiceNumber;

fn negate(value: Paisa) -> Result<Paisa, DomainError> {
    value
        .0
        .checked_neg()
        .map(Paisa)
        .ok_or(DomainError::AmountOutOfRange)
}

fn negate_line(line: &Line) -> Result<Line, DomainError> {
    Ok(Line {
        taxable: negate(line.taxable)?,
        cgst: negate(line.cgst)?,
        sgst: negate(line.sgst)?,
        igst: negate(line.igst)?,
        ..line.clone()
    })
}

fn negate_totals(totals: &Totals) -> Result<Totals, DomainError> {
    Ok(Totals {
        taxable: negate(totals.taxable)?,
        cgst: negate(totals.cgst)?,
        sgst: negate(totals.sgst)?,
        igst: negate(totals.igst)?,
        total: negate(totals.total)?,
    })
}

/// Build a credit note that negates every computed amount of `original`.
pub fn credit_note_of(
    original: &Invoice,
    number: InvoiceNumber,
    date: InvoiceDate,
) -> Result<Invoice, DomainError> {
    if original.status == Status::Cancelled {
        return Err(DomainError::OriginalCancelled);
    }
    let lines = original
        .lines
        .iter()
        .map(negate_line)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Invoice {
        kind: Kind::CreditNote,
        number,
        date,
        lines,
        totals: negate_totals(&original.totals)?,
        status: Status::Issued,
        credit_note_of: Some(original.number.clone()),
        ..original.clone()
    })
}
