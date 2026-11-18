//! The `append_block` transaction body (PGJ-9, PGJ-10).
use crate::error::store_err;
use crate::lock::begin_locked;
use crate::outbox::insert_events;
use crate::rows::i64_to_db;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{CommittedBlock, JournalError, JournalEvent, LedgerId};
use sqlx::PgPool;
/// Stores a block, its revisions and its events in one locked transaction, or nothing.
pub(crate) async fn append_block(
    pool: &PgPool,
    id: &LedgerId,
    block: &CommittedBlock,
    events: &[JournalEvent],
) -> Result<(), AppError> {
    let height = i64_to_db(block.height.0)?;
    let first_seq = i64_to_db(block.first_seq.0)?;
    let last_seq = i64_to_db(block.last_seq.0)?;
    let mut tx = begin_locked(pool, id).await?;
    let known = sqlx::query("SELECT 1 FROM ledgers WHERE id = $1")
        .bind(id.as_str())
        .fetch_optional(&mut *tx)
        .await
        .map_err(store_err)?;
    if known.is_none() {
        return Err(AppError::UnknownLedger);
    }
    let (next_seq, next_height): (i64, i64) = sqlx::query_as(
        "SELECT COALESCE(MAX(last_seq) + 1, 0)::bigint, COALESCE(MAX(height) + 1, 0)::bigint \
         FROM blocks WHERE ledger_id = $1",
    )
    .bind(id.as_str())
    .fetch_one(&mut *tx)
    .await
    .map_err(store_err)?;
    if first_seq != next_seq || height != next_height {
        return Err(AppError::Journal(JournalError::VersionConflict));
    }
    sqlx::query(
        "INSERT INTO blocks (ledger_id, height, first_seq, last_seq) VALUES ($1, $2, $3, $4)",
    )
    .bind(id.as_str())
    .bind(height)
    .bind(first_seq)
    .bind(last_seq)
    .execute(&mut *tx)
    .await
    .map_err(store_err)?;
    for r in &block.revisions {
        sqlx::query(
            "INSERT INTO revisions (ledger_id, seq, block_height, table_name, document_id, \
             version, deleted, canonical_bytes, leaf_hash) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(id.as_str())
        .bind(i64_to_db(r.seq.0)?)
        .bind(height)
        .bind(r.table.as_str())
        .bind(r.document_id.as_str())
        .bind(i64_to_db(r.version.0)?)
        .bind(r.deleted)
        .bind(&r.canonical_bytes)
        .bind(&r.leaf_hash[..])
        .execute(&mut *tx)
        .await
        .map_err(store_err)?;
    }
    insert_events(&mut tx, id, events).await?;
    tx.commit().await.map_err(store_err)
}
