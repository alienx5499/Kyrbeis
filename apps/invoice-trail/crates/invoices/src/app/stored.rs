//! Helpers shared by the change commands: decode a stored invoice, write an invoice with its index.
use super::business::{INDEX_TABLE, INVOICES_TABLE};
use super::error::AppError;
use super::issue::entry_of;
use super::port::{Port, PortError, Stored, Write};
use crate::app::document::{DocError, from_value, index_document, index_from_value, to_value};
use crate::domain::fy::FinancialYear;
use crate::domain::ids::index_id;
use crate::domain::index::Index;
use crate::domain::invoice::Invoice;

/// Read a stored document body back into an invoice.
pub fn decode(stored: &Stored) -> Result<Invoice, AppError> {
    from_value(&stored.data).map_err(|e| match e {
        DocError::Domain(d) => AppError::from(d),
        DocError::Field(_) => AppError::Port(PortError::Rejected("malformed document".to_owned())),
    })
}

/// The index of one financial year as read: its document id, content and stored version.
pub struct IndexState {
    key: String,
    index: Index,
    version: Option<u64>,
}

/// Read the index of `fy`; absent means a new index to be created.
pub async fn read_index(port: &impl Port, fy: FinancialYear) -> Result<IndexState, AppError> {
    let key = index_id(fy);
    Ok(match port.read(INDEX_TABLE, &key).await? {
        None => IndexState {
            key,
            index: Index::new(fy),
            version: None,
        },
        Some(s) => IndexState {
            key,
            index: index_from_value(&s.data)?,
            version: Some(s.version),
        },
    })
}

/// Commit `invoice` and its index entry as one block (invoice first), same actor and reason on both.
pub async fn commit_with_index(
    port: &impl Port,
    id: &str,
    invoice: &Invoice,
    invoice_version: Option<u64>,
    state: IndexState,
    (actor, reason): (&str, &str),
) -> Result<(), AppError> {
    let IndexState {
        key,
        mut index,
        version,
    } = state;
    let entry = entry_of(id, invoice);
    if !index.replace(entry.clone()) {
        index.push(entry)?;
    }
    let write = |table: &str, document_id: String, data, expected_version| Write {
        table: table.to_owned(),
        document_id,
        data,
        actor: actor.to_owned(),
        reason: reason.to_owned(),
        expected_version,
    };
    let writes = vec![
        write(
            INVOICES_TABLE,
            id.to_owned(),
            to_value(invoice),
            invoice_version,
        ),
        write(INDEX_TABLE, key, index_document(&index), version),
    ];
    port.commit(writes).await?;
    Ok(())
}
