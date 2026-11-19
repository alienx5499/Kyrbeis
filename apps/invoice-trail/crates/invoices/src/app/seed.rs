//! Command: seed the demo business in two blocks, safe to rerun (I12.2, I12.3, I12.4, I15.6).
//! Each block is followed by a digest, so the ledger shows digests from two points in its history.
use std::fmt;

use super::business::{INDEX_TABLE, INVOICES_TABLE};
use super::error::AppError;
use super::issue::{ACTOR, entry_of};
use super::port::{Port, Stored, Write};
use super::seed_data::{
    CANCEL_NOTE, CANCEL_NUMBER, CREDIT_NOTE_NUMBER, DEMO_DATE, EDIT_NOTE, EDIT_NUMBER,
    edited_input, phase_one_inputs,
};
use super::stored::decode;
use crate::app::document::{index_document, index_from_value, to_value};
use crate::domain::change::{Change, cancel, edit};
use crate::domain::credit_note::credit_note_of;
use crate::domain::fy::InvoiceDate;
use crate::domain::ids::{index_id, invoice_id};
use crate::domain::index::Index;
use crate::domain::invoice::{Invoice, build};
use crate::domain::number::InvoiceNumber;

/// Why seeding failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    /// No ledger id is configured; nothing was sent.
    LedgerIdMissing,
    App(AppError),
}

impl<E: Into<AppError>> From<E> for SeedError {
    fn from(e: E) -> Self {
        Self::App(e.into())
    }
}

impl fmt::Display for SeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LedgerIdMissing => {
                f.write_str("no ledger id is set; run `business create` first")
            }
            Self::App(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for SeedError {}

fn put(table: &str, id: &str, data: serde_json::Value, who: (&str, &str), v: Option<u64>) -> Write {
    Write {
        table: table.to_owned(),
        document_id: id.to_owned(),
        data,
        actor: who.0.to_owned(),
        reason: who.1.to_owned(),
        expected_version: v,
    }
}

fn id_of(inv: &Invoice) -> String {
    invoice_id(&inv.seller_gstin, inv.date.financial_year(), &inv.number)
}

/// Phase 1: every demo invoice and a new index, one block.
async fn phase_one(port: &impl Port, fy_index: &str, fy: Index) -> Result<Index, SeedError> {
    let mut index = fy;
    let mut writes = Vec::new();
    for input in phase_one_inputs().map_err(AppError::from)? {
        let inv = build(input).map_err(AppError::from)?;
        let id = id_of(&inv);
        index.push(entry_of(&id, &inv)).map_err(AppError::from)?;
        writes.push(put(
            INVOICES_TABLE,
            &id,
            to_value(&inv),
            (ACTOR, "issued"),
            None,
        ));
    }
    writes.push(put(
        INDEX_TABLE,
        fy_index,
        index_document(&index),
        (ACTOR, "issued"),
        None,
    ));
    port.commit(writes).await?;
    port.issue_digest().await?;
    Ok(index)
}

async fn read_target(port: &impl Port, number: &str) -> Result<(String, Stored), SeedError> {
    let probe = phase_one_inputs().map_err(AppError::from)?;
    let found = probe.iter().find(|i| i.number.as_str() == number);
    let id = found
        .map(|i| invoice_id(&i.seller_gstin, i.date.financial_year(), &i.number))
        .ok_or(AppError::NotFound)?;
    let stored = port
        .read(INVOICES_TABLE, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok((id, stored))
}

/// Phase 2: edit one invoice, cancel one, issue one credit note, update the index; one block.
async fn phase_two(
    port: &impl Port,
    index_key: &str,
    mut index: Index,
    index_version: u64,
) -> Result<(), SeedError> {
    let (edit_id, edit_stored) = read_target(port, EDIT_NUMBER).await?;
    let (cancel_id, cancel_stored) = read_target(port, CANCEL_NUMBER).await?;
    let mut writes = Vec::new();

    let note = Change::new(EDIT_NOTE.0, EDIT_NOTE.1).map_err(AppError::from)?;
    let edited = edit(
        &decode(&edit_stored)?,
        edited_input().map_err(AppError::from)?,
        &note,
    )
    .map_err(AppError::from)?;
    index.replace(entry_of(&edit_id, &edited));
    writes.push(put(
        INVOICES_TABLE,
        &edit_id,
        to_value(&edited),
        (&note.editor, &note.reason),
        Some(edit_stored.version),
    ));

    let gone = Change::new(CANCEL_NOTE.0, CANCEL_NOTE.1).map_err(AppError::from)?;
    let cancelled = cancel(&decode(&cancel_stored)?, &gone).map_err(AppError::from)?;
    index.replace(entry_of(&cancel_id, &cancelled));
    writes.push(put(
        INVOICES_TABLE,
        &cancel_id,
        to_value(&cancelled),
        (&gone.editor, &gone.reason),
        Some(cancel_stored.version),
    ));

    let number = InvoiceNumber::parse(CREDIT_NOTE_NUMBER).map_err(AppError::from)?;
    let date = InvoiceDate::parse(DEMO_DATE).map_err(AppError::from)?;
    let credit = credit_note_of(&edited, number, date).map_err(AppError::from)?;
    let credit_id = id_of(&credit);
    index
        .push(entry_of(&credit_id, &credit))
        .map_err(AppError::from)?;
    writes.push(put(
        INVOICES_TABLE,
        &credit_id,
        to_value(&credit),
        (ACTOR, "credit note"),
        None,
    ));
    writes.push(put(
        INDEX_TABLE,
        index_key,
        index_document(&index),
        (ACTOR, "credit note"),
        Some(index_version),
    ));
    port.commit(writes).await?;
    port.issue_digest().await?;
    Ok(())
}

/// Seed the demo data. `ledger_id` must be set (`business create` ran first). A command: on
/// success it returns nothing; a rerun after a full seed reads the index once and writes nothing.
pub async fn seed(port: &impl Port, ledger_id: Option<&str>) -> Result<(), SeedError> {
    if ledger_id.is_none_or(|id| id.trim().is_empty()) {
        return Err(SeedError::LedgerIdMissing);
    }
    let fy = InvoiceDate::parse(DEMO_DATE)
        .map_err(AppError::from)?
        .financial_year();
    let key = index_id(fy);
    match port.read(INDEX_TABLE, &key).await? {
        None => {
            let index = phase_one(port, &key, Index::new(fy)).await?;
            phase_two(port, &key, index, 0).await?;
            Ok(())
        }
        Some(stored) => {
            let index = index_from_value(&stored.data).map_err(AppError::from)?;
            if index
                .entries()
                .iter()
                .any(|e| e.number == CREDIT_NOTE_NUMBER)
            {
                return Ok(());
            }
            phase_two(port, &key, index, stored.version).await?;
            Ok(())
        }
    }
}
