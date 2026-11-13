//! Invoice numbers: 1 to 16 characters of A-Z a-z 0-9 / - (requirement I4). Pure, no IO.

use super::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InvoiceNumber(String);

impl InvoiceNumber {
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let allowed = |c: char| c.is_ascii_alphanumeric() || c == '/' || c == '-';
        let count = text.chars().count();
        if (1..=16).contains(&count) && text.chars().all(allowed) {
            Ok(Self(text.to_owned()))
        } else {
            Err(DomainError::BadInvoiceNumber)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
