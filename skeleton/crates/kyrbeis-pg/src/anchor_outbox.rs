//! `AnchorOutbox` over Postgres (ANC-11.1, ANC-14.1).
//!
//! One runtime query with bound parameters joins unacknowledged `DigestCreated`
//! outbox rows to their digest rows. Database failures become `AppError::Store`
//! with a fixed message.
use crate::error::store_err;
use crate::outbox::PgOutbox;
use crate::rows::{hash_from_db, u64_from_db};
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::ports::{AnchorOutbox, DigestWork};
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

const POLL_SQL: &str = "SELECT o.id AS outbox_id, o.ledger_id, d.id AS digest_id, \
    d.tip_seq, d.tree_size, d.root, d.issued_at \
    FROM outbox o JOIN digests d \
    ON d.ledger_id = o.ledger_id AND d.tree_size = (o.payload->>'tree_size')::bigint \
    WHERE o.kind = 'DigestCreated' AND o.acked_at IS NULL \
    ORDER BY o.id LIMIT $1";

/// Holds a cloned pool and the shared outbox for acknowledgements.
#[derive(Clone)]
pub struct PgAnchorOutbox {
    pool: PgPool,
    outbox: PgOutbox,
}

impl PgAnchorOutbox {
    pub fn new(pool: PgPool) -> Self {
        let outbox = PgOutbox::new(pool.clone());
        Self { pool, outbox }
    }
}

fn work_from_row(row: &PgRow) -> Result<DigestWork, AppError> {
    let ledger: String = row.try_get("ledger_id").map_err(store_err)?;
    let digest_id: String = row.try_get("digest_id").map_err(store_err)?;
    let root: Vec<u8> = row.try_get("root").map_err(store_err)?;
    Ok(DigestWork {
        outbox_id: row.try_get("outbox_id").map_err(store_err)?,
        ledger: LedgerId::new(ledger),
        digest_id: DigestId::new(digest_id),
        digest: Digest {
            tip_seq: RevisionSeq(u64_from_db(row.try_get("tip_seq").map_err(store_err)?)?),
            tree_size: u64_from_db(row.try_get("tree_size").map_err(store_err)?)?,
            root: hash_from_db(&root)?,
            issued_at: row.try_get("issued_at").map_err(store_err)?,
        },
    })
}

impl AnchorOutbox for PgAnchorOutbox {
    async fn poll(&self, limit: u32) -> Result<Vec<DigestWork>, AnchoringError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let rows = sqlx::query(POLL_SQL)
            .bind(i64::from(limit))
            .fetch_all(&self.pool)
            .await
            .map_err(store_err)?;
        Ok(rows
            .iter()
            .map(work_from_row)
            .collect::<Result<_, AppError>>()?)
    }

    async fn ack(&self, outbox_id: i64) -> Result<(), AnchoringError> {
        Ok(self.outbox.ack(outbox_id).await?)
    }
}
