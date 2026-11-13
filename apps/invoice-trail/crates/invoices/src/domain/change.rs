//! Edits and cancellations: every change carries a reason and an editor. No delete exists.
use super::error::DomainError;
use super::invoice::{Invoice, InvoiceInput, Status, build};

/// Why and by whom an invoice was changed. Both fields are trimmed and non-empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub reason: String,
    pub editor: String,
}

impl Change {
    /// Trim both fields; a blank reason (checked first) or editor is rejected.
    pub fn new(reason: &str, editor: &str) -> Result<Self, DomainError> {
        let reason = reason.trim();
        let editor = editor.trim();
        if reason.is_empty() {
            return Err(DomainError::BlankReason);
        }
        if editor.is_empty() {
            return Err(DomainError::BlankEditor);
        }
        Ok(Self {
            reason: reason.to_owned(),
            editor: editor.to_owned(),
        })
    }
}

/// Rebuild an issued invoice from new input. The number must stay the same.
pub fn edit(
    original: &Invoice,
    input: InvoiceInput,
    _change: &Change,
) -> Result<Invoice, DomainError> {
    if original.status == Status::Cancelled {
        return Err(DomainError::AlreadyCancelled);
    }
    if input.number != original.number {
        return Err(DomainError::NumberChanged);
    }
    build(input)
}

/// The same invoice with status cancelled.
pub fn cancel(original: &Invoice, _change: &Change) -> Result<Invoice, DomainError> {
    if original.status == Status::Cancelled {
        return Err(DomainError::AlreadyCancelled);
    }
    let mut cancelled = original.clone();
    cancelled.status = Status::Cancelled;
    Ok(cancelled)
}
