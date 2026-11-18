//! Command: issue an invoice and update the year's index in one block (I4.3, I9.2, I12.1).
use super::business::{INDEX_TABLE, INVOICES_TABLE};
use super::error::AppError;
use super::port::{Port, Write};
use crate::app::document::{index_document, index_from_value, to_value};
use crate::domain::ids::{index_id, invoice_id};
use crate::domain::index::{Index, IndexEntry};
use crate::domain::invoice::{Invoice, InvoiceInput, Kind, Status, build};

/// Actor recorded on issue: there is no editor yet (design gap 4).
pub const ACTOR: &str = "invoice-trail";

/// The document id of an issued invoice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceId(pub String);

/// The index line of an invoice.
pub fn entry_of(id: &str, inv: &Invoice) -> IndexEntry {
    IndexEntry {
        invoice_id: id.to_owned(),
        number: inv.number.as_str().to_owned(),
        date: inv.date.as_str(),
        buyer: inv.buyer_name.clone(),
        total: inv.totals.total,
        status: match inv.status {
            Status::Issued => "issued",
            Status::Cancelled => "cancelled",
        }
        .to_owned(),
        kind: match inv.kind {
            Kind::Invoice => "invoice",
            Kind::CreditNote => "credit_note",
        }
        .to_owned(),
    }
}

/// Issue an invoice: two reads and one block of two puts.
pub async fn issue_invoice(port: &impl Port, input: InvoiceInput) -> Result<InvoiceId, AppError> {
    let invoice = build(input)?;
    let fy = invoice.date.financial_year();
    let id = invoice_id(&invoice.seller_gstin, fy, &invoice.number);
    if port.read(INVOICES_TABLE, &id).await?.is_some() {
        return Err(AppError::DuplicateNumber);
    }
    let index_key = index_id(fy);
    let stored = port.read(INDEX_TABLE, &index_key).await?;
    let (mut index, expected_version) = match stored {
        None => (Index::new(fy), None),
        Some(s) => (index_from_value(&s.data)?, Some(s.version)),
    };
    index.push(entry_of(&id, &invoice))?;
    let writes = vec![
        Write {
            table: INVOICES_TABLE.to_owned(),
            document_id: id.clone(),
            data: to_value(&invoice),
            actor: ACTOR.to_owned(),
            reason: "issued".to_owned(),
            expected_version: None,
        },
        Write {
            table: INDEX_TABLE.to_owned(),
            document_id: index_key,
            data: index_document(&index),
            actor: ACTOR.to_owned(),
            reason: "issued".to_owned(),
            expected_version,
        },
    ];
    port.commit(writes).await?;
    Ok(InvoiceId(id))
}
