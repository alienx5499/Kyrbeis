//! Command: cancel an issued invoice; it is never deleted (I5, I8, I15).
use super::business::INVOICES_TABLE;
use super::error::AppError;
use super::issue::InvoiceId;
use super::port::Port;
use super::stored::{commit_with_index, decode, read_index};
use crate::domain::change::{Change, cancel};

/// Cancel: reason checked first, then GET invoice, GET index, one POST with the version just read.
pub async fn cancel_invoice(
    port: &impl Port,
    target: &InvoiceId,
    reason: &str,
    editor: &str,
) -> Result<InvoiceId, AppError> {
    let change = Change::new(reason, editor)?;
    let stored = port
        .read(INVOICES_TABLE, &target.0)
        .await?
        .ok_or(AppError::NotFound)?;
    let original = decode(&stored)?;
    let cancelled = cancel(&original, &change)?;
    let state = read_index(port, original.date.financial_year()).await?;
    let actor = (change.editor.as_str(), change.reason.as_str());
    commit_with_index(
        port,
        &target.0,
        &cancelled,
        Some(stored.version),
        state,
        actor,
    )
    .await?;
    Ok(target.clone())
}
