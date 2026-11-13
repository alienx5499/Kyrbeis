//! Domain errors for invoice values.
use std::fmt;

/// Why a domain value was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainError {
    /// Amount text has three or more decimal places.
    TooManyDecimals,
    /// Amount is 2^53 paisa or more in absolute value.
    AmountOutOfRange,
    /// Amount text does not match the grammar.
    MalformedAmount,
    /// GSTIN is not 15 characters of the expected shape or fails its check.
    BadGstin,
    /// State code is not a known two-digit code.
    BadStateCode,
    /// Date is not a valid calendar date.
    BadDate,
    /// Invoice number is empty, too long, or has disallowed characters.
    BadInvoiceNumber,
    /// The index already holds the maximum number of entries.
    IndexFull,
    /// A stored index document does not have the expected shape.
    BadIndex,
    /// An edit or cancellation has an empty or whitespace-only reason.
    BlankReason,
    /// An edit or cancellation has an empty or whitespace-only editor.
    BlankEditor,
    /// An edit tried to change the invoice number.
    NumberChanged,
    /// The invoice is already cancelled and cannot be edited or cancelled again.
    AlreadyCancelled,
    /// A credit note cannot be issued against a cancelled invoice.
    OriginalCancelled,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::TooManyDecimals => "amount has more than two decimal places",
            Self::AmountOutOfRange => "amount is out of range",
            Self::MalformedAmount => "amount is malformed",
            Self::BadGstin => "GSTIN is invalid",
            Self::BadStateCode => "state code is invalid",
            Self::BadDate => "date is invalid",
            Self::BadInvoiceNumber => "invoice number is invalid",
            Self::IndexFull => "index is full",
            Self::BadIndex => "index document is malformed",
            Self::BlankReason => "a reason is required",
            Self::BlankEditor => "an editor is required",
            Self::NumberChanged => "the invoice number cannot change",
            Self::AlreadyCancelled => "the invoice is already cancelled",
            Self::OriginalCancelled => "the original invoice is cancelled",
        };
        f.write_str(text)
    }
}

impl std::error::Error for DomainError {}
