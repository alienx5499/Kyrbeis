//! `AnchorStore` over Postgres (ANC-14).
//!
//! All queries are runtime queries with bound parameters (ANC-14.1). Database
//! failures become `AppError::Store` with a fixed message (ANC-14.4).
use crate::error::store_err;
use crate::rows::{hash_from_db, i64_to_db, u64_from_db};
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::receipts::{decode_receipts, encode_receipts};
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ledger::{AppError, Hash};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

const COLUMNS: &str = "digest_id, ledger_id, root, state, receipts, attempts, \
    bitcoin_height, bitcoin_block_hash, proof, version, submitted_at, requested_at, \
    last_error, failure_reason";

/// Holds a cloned pool and nothing else.
#[derive(Clone)]
pub struct PgAnchorStore {
    pool: PgPool,
}

impl PgAnchorStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn bad_row() -> AppError {
    AppError::Store("bad stored row".into())
}

fn conflict() -> AnchoringError {
    AnchoringError::StoreConflict
}

/// State columns as stored; every column not used by the state is `None`.
#[derive(Default)]
struct StateColumns {
    name: &'static str,
    receipts: Option<Vec<u8>>,
    height: Option<i64>,
    block_hash: Option<Vec<u8>>,
    proof: Option<Vec<u8>>,
    failure_reason: Option<String>,
}

fn state_to_columns(state: &AnchorState) -> Result<StateColumns, AppError> {
    let mut c = StateColumns::default();
    match state {
        AnchorState::Requested => c.name = "requested",
        AnchorState::Pending { receipts } => {
            c.name = "pending";
            c.receipts =
                Some(encode_receipts(receipts).map_err(|e| AppError::Store(e.text().to_string()))?);
        }
        AnchorState::Confirmed {
            bitcoin_height,
            bitcoin_block_hash,
            proof_bytes,
        } => {
            c.name = "confirmed";
            c.height = Some(i64_to_db(*bitcoin_height)?);
            c.block_hash = Some(bitcoin_block_hash.to_vec());
            c.proof = Some(proof_bytes.clone());
        }
        AnchorState::Failed { reason } => {
            c.name = "failed";
            c.failure_reason = Some(reason.clone());
        }
    }
    Ok(c)
}

fn state_from_row(row: &PgRow, name: &str) -> Result<AnchorState, AppError> {
    let receipts: Option<Vec<u8>> = row.try_get("receipts").map_err(store_err)?;
    let height: Option<i64> = row.try_get("bitcoin_height").map_err(store_err)?;
    let block_hash: Option<Vec<u8>> = row.try_get("bitcoin_block_hash").map_err(store_err)?;
    let proof: Option<Vec<u8>> = row.try_get("proof").map_err(store_err)?;
    let reason: Option<String> = row.try_get("failure_reason").map_err(store_err)?;
    let no_confirm = height.is_none() && block_hash.is_none() && proof.is_none();
    match (name, receipts, height, block_hash, proof, reason) {
        ("requested", None, None, None, None, None) => Ok(AnchorState::Requested),
        ("pending", Some(bytes), None, None, None, None) => Ok(AnchorState::Pending {
            receipts: decode_receipts(&bytes).map_err(|_| bad_row())?,
        }),
        ("confirmed", None, Some(h), Some(hash), Some(proof_bytes), None) => {
            Ok(AnchorState::Confirmed {
                bitcoin_height: u64_from_db(h)?,
                bitcoin_block_hash: hash_from_db(&hash)?,
                proof_bytes,
            })
        }
        ("failed", None, _, _, _, Some(reason)) if no_confirm => Ok(AnchorState::Failed { reason }),
        _ => Err(bad_row()),
    }
}

fn anchor_from_row(row: &PgRow) -> Result<Anchor, AppError> {
    let digest_id: String = row.try_get("digest_id").map_err(store_err)?;
    let ledger: String = row.try_get("ledger_id").map_err(store_err)?;
    let root: Vec<u8> = row.try_get("root").map_err(store_err)?;
    let name: String = row.try_get("state").map_err(store_err)?;
    let attempts: i32 = row.try_get("attempts").map_err(store_err)?;
    let version: i64 = row.try_get("version").map_err(store_err)?;
    let submitted_at: Option<i64> = row.try_get("submitted_at").map_err(store_err)?;
    let requested_at: Option<i64> = row.try_get("requested_at").map_err(store_err)?;
    let root: Hash = hash_from_db(&root)?;
    Ok(Anchor {
        digest_id: DigestId::new(digest_id),
        ledger: LedgerId::new(ledger),
        root,
        state: state_from_row(row, &name)?,
        version: u64_from_db(version)?,
        attempts: u32::try_from(attempts).map_err(|_| bad_row())?,
        requested_at: u64_from_db(requested_at.ok_or_else(bad_row)?)?,
        submitted_at: submitted_at.map(u64_from_db).transpose()?,
        last_error: row.try_get("last_error").map_err(store_err)?,
    })
}

/// Values shared by the insert and the update.
struct Bound {
    cols: StateColumns,
    attempts: i32,
    version: i64,
    submitted_at: Option<i64>,
    requested_at: i64,
}

fn bind_values(a: &Anchor) -> Result<Bound, AppError> {
    Ok(Bound {
        cols: state_to_columns(&a.state)?,
        attempts: i32::try_from(a.attempts)
            .map_err(|_| AppError::Store("value out of range".into()))?,
        version: i64_to_db(a.version)?,
        submitted_at: a.submitted_at.map(i64_to_db).transpose()?,
        requested_at: i64_to_db(a.requested_at)?,
    })
}

impl AnchorStore for PgAnchorStore {
    async fn get(&self, id: &DigestId) -> Result<Option<Anchor>, AnchoringError> {
        let sql = format!("SELECT {COLUMNS} FROM anchors WHERE digest_id = $1");
        // Only constant column lists are formatted in; every value is bound.
        let row = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(store_err)?;
        Ok(row.as_ref().map(anchor_from_row).transpose()?)
    }

    async fn get_many(&self, ids: &[DigestId]) -> Result<Vec<Anchor>, AnchoringError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let sql = format!("SELECT {COLUMNS} FROM anchors WHERE digest_id = ANY($1)");
        let ids: Vec<&str> = ids.iter().map(DigestId::as_str).collect();
        // Only constant column lists are formatted in; every value is bound.
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(ids)
            .fetch_all(&self.pool)
            .await
            .map_err(store_err)?;
        Ok(rows
            .iter()
            .map(anchor_from_row)
            .collect::<Result<_, AppError>>()?)
    }

    async fn save(&self, a: &Anchor, expected_version: Option<u64>) -> Result<(), AnchoringError> {
        let b = bind_values(a)?;
        let done = match expected_version {
            None => {
                if a.version != 0 {
                    return Err(conflict());
                }
                sqlx::query(
                    "INSERT INTO anchors (digest_id, ledger_id, root, state, receipts, \
                     attempts, bitcoin_height, bitcoin_block_hash, proof, version, \
                     submitted_at, requested_at, last_error, failure_reason) \
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) \
                     ON CONFLICT DO NOTHING",
                )
                .bind(a.digest_id.as_str())
                .bind(a.ledger.as_str())
                .bind(a.root.as_slice())
                .bind(b.cols.name)
                .bind(&b.cols.receipts)
                .bind(b.attempts)
                .bind(b.cols.height)
                .bind(&b.cols.block_hash)
                .bind(&b.cols.proof)
                .bind(b.version)
                .bind(b.submitted_at)
                .bind(b.requested_at)
                .bind(&a.last_error)
                .bind(&b.cols.failure_reason)
                .execute(&self.pool)
                .await
                .map_err(store_err)?
            }
            Some(expected) => sqlx::query(
                "UPDATE anchors SET state = $3, receipts = $4, attempts = $5, \
                 bitcoin_height = $6, bitcoin_block_hash = $7, proof = $8, \
                 version = $9, submitted_at = $10, requested_at = $11, \
                 last_error = $12, failure_reason = $13, updated_at = now() \
                 WHERE digest_id = $1 AND version = $2",
            )
            .bind(a.digest_id.as_str())
            .bind(i64_to_db(expected)?)
            .bind(b.cols.name)
            .bind(&b.cols.receipts)
            .bind(b.attempts)
            .bind(b.cols.height)
            .bind(&b.cols.block_hash)
            .bind(&b.cols.proof)
            .bind(b.version)
            .bind(b.submitted_at)
            .bind(b.requested_at)
            .bind(&a.last_error)
            .bind(&b.cols.failure_reason)
            .execute(&self.pool)
            .await
            .map_err(store_err)?,
        };
        if done.rows_affected() == 0 {
            return Err(conflict());
        }
        Ok(())
    }

    async fn list_pending(&self, limit: u32) -> Result<Vec<Anchor>, AnchoringError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM anchors WHERE state = 'pending' \
             ORDER BY digest_id LIMIT $1"
        );
        // Only constant column lists are formatted in; every value is bound.
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(i64::from(limit))
            .fetch_all(&self.pool)
            .await
            .map_err(store_err)?;
        Ok(rows
            .iter()
            .map(anchor_from_row)
            .collect::<Result<_, AppError>>()?)
    }

    async fn last_submitted_at(&self, ledger: &LedgerId) -> Result<Option<u64>, AnchoringError> {
        let row = sqlx::query("SELECT max(submitted_at) AS last FROM anchors WHERE ledger_id = $1")
            .bind(ledger.as_str())
            .fetch_one(&self.pool)
            .await
            .map_err(store_err)?;
        let last: Option<i64> = row.try_get("last").map_err(store_err)?;
        Ok(last.map(u64_from_db).transpose()?)
    }
}
