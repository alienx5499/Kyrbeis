//! Command: issue a credit note against an issued invoice (I5, I8.2, I15).
use super::business::INVOICES_TABLE;
use super::error::AppError;
use super::issue::{ACTOR, InvoiceId};
use super::port::Port;
use super::stored::{commit_with_index, decode, read_index};
use crate::domain::credit_note::credit_note_of;
use crate::domain::fy::InvoiceDate;
use crate::domain::ids::invoice_id;
use crate::domain::number::InvoiceNumber;

/// Credit note: GET original, GET the new number (must be absent), GET index, one POST creating the note.
pub async fn issue_credit_note(
    port: &impl Port,
    original: &InvoiceId,
    number: InvoiceNumber,
    date: InvoiceDate,
) -> Result<InvoiceId, AppError> {
    let stored = port
        .read(INVOICES_TABLE, &original.0)
        .await?
        .ok_or(AppError::NotFound)?;
    let base = decode(&stored)?;
    let note = credit_note_of(&base, number, date)?;
    let fy = note.date.financial_year();
    let id = invoice_id(&note.seller_gstin, fy, &note.number);
    if port.read(INVOICES_TABLE, &id).await?.is_some() {
        return Err(AppError::DuplicateNumber);
    }
    let state = read_index(port, fy).await?;
    commit_with_index(port, &id, &note, None, state, (ACTOR, "credit note")).await?;
    Ok(InvoiceId(id))
}
