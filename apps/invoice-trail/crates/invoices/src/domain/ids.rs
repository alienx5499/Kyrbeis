//! Deterministic document ids derived from SHA-256 (requirements I4.2, I9.1).
use super::fy::FinancialYear;
use super::gstin::Gstin;
use super::number::InvoiceNumber;
use sha2::{Digest, Sha256};

/// First 16 bytes of SHA-256 of `bytes`, lowercase hex in 8-4-4-4-12 groups.
pub fn uuid_from_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let hex: String = digest[..16].iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// Id of an invoice: `<gstin>|<fy>|<number>`.
pub fn invoice_id(gstin: &Gstin, fy: FinancialYear, number: &InvoiceNumber) -> String {
    let input = format!("{}|{}|{}", gstin.as_str(), fy.start_year(), number.as_str());
    uuid_from_sha256(input.as_bytes())
}

/// Id of the index document of a financial year: `index|<fy>`.
pub fn index_id(fy: FinancialYear) -> String {
    uuid_from_sha256(format!("index|{}", fy.start_year()).as_bytes())
}
