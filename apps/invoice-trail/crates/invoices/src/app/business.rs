//! Command: create a business ledger with its two tables (I8.1).
use super::error::AppError;
use super::port::Port;
use crate::domain::gstin::Gstin;

pub const INVOICES_TABLE: &str = "invoices";
pub const INDEX_TABLE: &str = "index";

/// Create the ledger `invoice-trail-<gstin>` and its tables. Returns the ledger id.
pub async fn create_business(port: &impl Port, gstin: &Gstin) -> Result<String, AppError> {
    let name = format!("invoice-trail-{}", gstin.as_str().to_lowercase());
    let ledger_id = port.create_ledger(&name).await?;
    port.create_table(&ledger_id, INVOICES_TABLE).await?;
    port.create_table(&ledger_id, INDEX_TABLE).await?;
    Ok(ledger_id)
}
