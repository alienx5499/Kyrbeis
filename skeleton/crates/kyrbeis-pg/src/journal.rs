//! `JournalStore` over Postgres: ledger, table and read methods (PGJ-11, PGJ-12).
use crate::error::store_err;
use crate::outbox::insert_events;
use crate::rows::{
    RevisionRow, document_from_db, hash_from_db, i64_to_db, table_from_db, u64_from_db,
};
use kyrbeis_ledger::domain::journal::{
    CommittedBlock, DocumentId, JournalEvent, LedgerId, LedgerTip, RevisionRecord, RevisionSeq,
    TableName, Version,
};
use kyrbeis_ledger::{AppError, Hash, JournalStore};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, PgPool, Row};
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

const REVISION_COLUMNS: &str =
    "seq, table_name, document_id, version, deleted, canonical_bytes, leaf_hash";
/// Per revision in seq order, only what `LedgerTip::restore` needs: no preimage.
const TIP_SQL: &str = "SELECT table_name, document_id, version, deleted, leaf_hash \
     FROM revisions WHERE ledger_id = $1 ORDER BY seq";

/// Holds a cloned pool and nothing else.
#[derive(Clone)]
pub struct PgJournalStore {
    pool: PgPool,
}

impl PgJournalStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

async fn ledger_exists(conn: &mut PgConnection, id: &LedgerId) -> Result<bool, AppError> {
    let row = sqlx::query("SELECT 1 FROM ledgers WHERE id = $1")
        .bind(id.as_str())
        .fetch_optional(&mut *conn)
        .await
        .map_err(store_err)?;
    Ok(row.is_some())
}

/// `rows` as read. Only an empty read needs the ledger check: a row already
/// proves the ledger exists, so a read that finds rows costs one round trip.
async fn known_ledger(
    conn: &mut PgConnection,
    id: &LedgerId,
    rows: Vec<PgRow>,
) -> Result<Vec<PgRow>, AppError> {
    if rows.is_empty() && !ledger_exists(conn, id).await? {
        return Err(AppError::UnknownLedger);
    }
    Ok(rows)
}

fn revision_row(row: &PgRow) -> Result<RevisionRow, AppError> {
    Ok(RevisionRow {
        seq: row.try_get("seq").map_err(store_err)?,
        table_name: row.try_get("table_name").map_err(store_err)?,
        document_id: row.try_get("document_id").map_err(store_err)?,
        version: row.try_get("version").map_err(store_err)?,
        deleted: row.try_get("deleted").map_err(store_err)?,
        canonical_bytes: row.try_get("canonical_bytes").map_err(store_err)?,
        leaf_hash: row.try_get("leaf_hash").map_err(store_err)?,
    })
}

type DocState = ((TableName, DocumentId), (Version, bool));

/// Leaf hashes in seq order and the last state of each document. Rows are read in
/// seq order, so the last row of a document is its newest; only those get decoded.
fn tip_parts(rows: &[PgRow]) -> Result<(Vec<Hash>, Vec<DocState>), AppError> {
    let mut hashes = Vec::with_capacity(rows.len());
    let mut last: HashMap<(&str, &str), (i64, bool)> = HashMap::new();
    for r in rows {
        hashes.push(hash_from_db(r.try_get("leaf_hash").map_err(store_err)?)?);
        let key = (
            r.try_get("table_name").map_err(store_err)?,
            r.try_get("document_id").map_err(store_err)?,
        );
        let state = (
            r.try_get("version").map_err(store_err)?,
            r.try_get("deleted").map_err(store_err)?,
        );
        last.insert(key, state);
    }
    let states = last
        .into_iter()
        .map(|((table, doc), (version, deleted))| {
            let key = (table_from_db(table)?, document_from_db(doc)?);
            Ok((key, (Version(u64_from_db(version)?), deleted)))
        })
        .collect::<Result<_, AppError>>()?;
    Ok((hashes, states))
}

fn records(rows: &[PgRow]) -> Result<Vec<RevisionRecord>, AppError> {
    rows.iter()
        .map(|r| revision_row(r)?.into_record())
        .collect()
}

/// Rows that decode, and the column `seq` of each row that does not (T14.1).
fn records_lenient(rows: &[PgRow]) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError> {
    let (mut good, mut bad) = (Vec::new(), Vec::new());
    for r in rows {
        let raw = revision_row(r)?;
        let seq = raw.seq;
        match raw.into_record() {
            Ok(record) => good.push(record),
            Err(_) => bad.push(RevisionSeq(u64_from_db(seq)?)),
        }
    }
    Ok((good, bad))
}

impl PgJournalStore {
    /// The `columns` of the rows of a seq range in seq order, as stored.
    async fn range_rows(
        &self,
        id: &LedgerId,
        range: &Range<u64>,
        columns: &str,
    ) -> Result<Vec<PgRow>, AppError> {
        let mut conn = self.pool.acquire().await.map_err(store_err)?;
        if range.start >= range.end {
            return known_ledger(&mut conn, id, Vec::new()).await;
        }
        // Bounds beyond i64 clamp to what can exist.
        let start = i64_to_db(range.start).unwrap_or(i64::MAX);
        let end = i64_to_db(range.end).unwrap_or(i64::MAX);
        let sql = format!(
            "SELECT {columns} FROM revisions \
             WHERE ledger_id = $1 AND seq >= $2 AND seq < $3 ORDER BY seq"
        );
        // Only constant column lists are formatted in; every value is bound.
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id.as_str())
            .bind(start)
            .bind(end)
            .fetch_all(&mut *conn)
            .await
            .map_err(store_err)?;
        known_ledger(&mut conn, id, rows).await
    }

    /// The rows of one document, `order` appended to the query, as stored.
    async fn document_rows(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &DocumentId,
        order: &str,
    ) -> Result<Vec<PgRow>, AppError> {
        let mut conn = self.pool.acquire().await.map_err(store_err)?;
        let sql = format!(
            "SELECT {REVISION_COLUMNS} FROM revisions \
             WHERE ledger_id = $1 AND table_name = $2 AND document_id = $3 {order}"
        );
        // Only constant column lists and orderings are formatted in; every value is bound.
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(ledger.as_str())
            .bind(table.as_str())
            .bind(doc.as_str())
            .fetch_all(&mut *conn)
            .await
            .map_err(store_err)?;
        known_ledger(&mut conn, ledger, rows).await
    }
}

impl JournalStore for PgJournalStore {
    async fn create_ledger(&self, id: &LedgerId) -> Result<(), AppError> {
        let done = sqlx::query("INSERT INTO ledgers (id) VALUES ($1) ON CONFLICT DO NOTHING")
            .bind(id.as_str())
            .execute(&self.pool)
            .await
            .map_err(store_err)?;
        if done.rows_affected() == 0 {
            return Err(AppError::Store("ledger already exists".into()));
        }
        Ok(())
    }

    async fn load_tip(&self, id: &LedgerId) -> Result<LedgerTip, AppError> {
        // One REPEATABLE READ snapshot for all reads; no lock, no writes.
        let mut tx = self.pool.begin().await.map_err(store_err)?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await
            .map_err(store_err)?;
        if !ledger_exists(&mut tx, id).await? {
            return Err(AppError::UnknownLedger);
        }
        let names = sqlx::query("SELECT name FROM tables WHERE ledger_id = $1")
            .bind(id.as_str())
            .fetch_all(&mut *tx)
            .await
            .map_err(store_err)?;
        let mut tables = BTreeSet::new();
        for row in &names {
            let name: String = row.try_get("name").map_err(store_err)?;
            tables.insert(table_from_db(&name)?);
        }
        let rows = sqlx::query(TIP_SQL)
            .bind(id.as_str())
            .fetch_all(&mut *tx)
            .await
            .map_err(store_err)?;
        let next_height: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(height) + 1, 0)::bigint FROM blocks WHERE ledger_id = $1",
        )
        .bind(id.as_str())
        .fetch_one(&mut *tx)
        .await
        .map_err(store_err)?;
        let (hashes, states) = tip_parts(&rows)?;
        Ok(LedgerTip::restore(
            id.clone(),
            tables,
            hashes,
            states,
            u64_from_db(next_height)?,
        ))
    }

    async fn create_table(
        &self,
        id: &LedgerId,
        table: &TableName,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await.map_err(store_err)?;
        if !ledger_exists(&mut tx, id).await? {
            return Err(AppError::UnknownLedger);
        }
        let done = sqlx::query(
            "INSERT INTO tables (ledger_id, name) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(id.as_str())
        .bind(table.as_str())
        .execute(&mut *tx)
        .await
        .map_err(store_err)?;
        if done.rows_affected() == 0 {
            return Err(AppError::Store("table already stored".into()));
        }
        insert_events(&mut tx, id, events).await?;
        tx.commit().await.map_err(store_err)
    }

    async fn append_block(
        &self,
        id: &LedgerId,
        block: &CommittedBlock,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        crate::block::append_block(&self.pool, id, block, events).await
    }

    async fn revisions(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        records(&self.range_rows(id, &range, REVISION_COLUMNS).await?)
    }

    /// Reads the hash column alone: 32 bytes a row instead of the whole row.
    async fn leaf_hashes(&self, id: &LedgerId, range: Range<u64>) -> Result<Vec<Hash>, AppError> {
        let rows = self.range_rows(id, &range, "leaf_hash").await?;
        rows.iter()
            .map(|r| hash_from_db(&r.try_get::<Vec<u8>, _>("leaf_hash").map_err(store_err)?))
            .collect()
    }

    async fn revisions_lenient(
        &self,
        id: &LedgerId,
        range: Range<u64>,
    ) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError> {
        records_lenient(&self.range_rows(id, &range, REVISION_COLUMNS).await?)
    }

    /// Served by the unique index on (ledger_id, table_name, document_id, version).
    async fn document_revisions(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &DocumentId,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        records(
            &self
                .document_rows(ledger, table, doc, "ORDER BY seq")
                .await?,
        )
    }

    /// One row; per document, version order is seq order, so the index serves it.
    async fn latest_revision(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &DocumentId,
    ) -> Result<Option<RevisionRecord>, AppError> {
        let rows = self
            .document_rows(ledger, table, doc, "ORDER BY version DESC LIMIT 1")
            .await?;
        Ok(records(&rows)?.pop())
    }
}
