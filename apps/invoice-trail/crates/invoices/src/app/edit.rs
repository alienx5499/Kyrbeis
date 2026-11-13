//! Command: edit an issued invoice; the invoice and its index entry change in one block (I3, I8, I15).
use super::business::INVOICES_TABLE;
use super::error::AppError;
use super::issue::InvoiceId;
use super::port::Port;
use super::stored::{commit_with_index, decode, read_index};
use crate::domain::change::{Change, edit};
use crate::domain::invoice::InvoiceInput;

/// Edit: reason checked first, then GET invoice, GET index, one POST with the version just read.
pub async fn edit_invoice(
    port: &impl Port,
    target: &InvoiceId,
    input: InvoiceInput,
    reason: &str,
    editor: &str,
) -> Result<InvoiceId, AppError> {
    let change = Change::new(reason, editor)?;
    let stored = port
        .read(INVOICES_TABLE, &target.0)
        .await?
        .ok_or(AppError::NotFound)?;
    let original = decode(&stored)?;
    let updated = edit(&original, input, &change)?;
    let state = read_index(port, original.date.financial_year()).await?;
    let actor = (change.editor.as_str(), change.reason.as_str());
    commit_with_index(
        port,
        &target.0,
        &updated,
        Some(stored.version),
        state,
        actor,
    )
    .await?;
    Ok(target.clone())
}
