//! `DigestStore` over Postgres (PGJ-13).
use crate::error::store_err;
use crate::lock::begin_locked;
use crate::outbox::insert_events;
use crate::rows::{hash_from_db, i64_to_db, u64_from_db};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, JournalEvent, LedgerId, RevisionSeq};
use kyrbeis_ledger::{AppError, DigestStore};
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

const DIGEST_COLUMNS: &str = "id, tip_seq, tree_size, root, issued_at";

/// Holds a cloned pool and nothing else.
#[derive(Clone)]
pub struct PgDigestStore {
    pool: PgPool,
}

impl PgDigestStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn digest_from_row(row: &PgRow) -> Result<Digest, AppError> {
    let root: Vec<u8> = row.try_get("root").map_err(store_err)?;
    Ok(Digest {
        tip_seq: RevisionSeq(u64_from_db(row.try_get("tip_seq").map_err(store_err)?)?),
        tree_size: u64_from_db(row.try_get("tree_size").map_err(store_err)?)?,
        root: hash_from_db(&root)?,
        issued_at: row.try_get("issued_at").map_err(store_err)?,
    })
}

impl DigestStore for PgDigestStore {
    async fn save(
        &self,
        ledger: &LedgerId,
        id: &DigestId,
        digest: &Digest,
        events: &[JournalEvent],
    ) -> Result<(), AppError> {
        let mut tx = begin_locked(&self.pool, ledger).await?;
        let done = sqlx::query(
            "INSERT INTO digests (id, ledger_id, tip_seq, tree_size, root, issued_at) \
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT DO NOTHING",
        )
        .bind(id.as_str())
        .bind(ledger.as_str())
        .bind(i64_to_db(digest.tip_seq.0)?)
        .bind(i64_to_db(digest.tree_size)?)
        .bind(digest.root.as_slice())
        .bind(&digest.issued_at)
        .execute(&mut *tx)
        .await
        .map_err(store_err)?;
        if done.rows_affected() == 0 {
            // Dropping the transaction rolls back; no outbox row is written.
            return Err(AppError::Store("digest already stored".into()));
        }
        insert_events(&mut tx, ledger, events).await?;
        tx.commit().await.map_err(store_err)
    }

    async fn list(&self, ledger: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError> {
        let sql =
            format!("SELECT {DIGEST_COLUMNS} FROM digests WHERE ledger_id = $1 ORDER BY tree_size");
        // Only constant column lists are formatted in; every value is bound.
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(ledger.as_str())
            .fetch_all(&self.pool)
            .await
            .map_err(store_err)?;
        rows.iter()
            .map(|r| {
                let id: String = r.try_get("id").map_err(store_err)?;
                Ok((DigestId::new(id), digest_from_row(r)?))
            })
            .collect()
    }

    async fn get(&self, ledger: &LedgerId, id: &DigestId) -> Result<Option<Digest>, AppError> {
        let sql = format!("SELECT {DIGEST_COLUMNS} FROM digests WHERE ledger_id = $1 AND id = $2");
        // Only constant column lists are formatted in; every value is bound.
        let row = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(ledger.as_str())
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(store_err)?;
        row.as_ref().map(digest_from_row).transpose()
    }
}
