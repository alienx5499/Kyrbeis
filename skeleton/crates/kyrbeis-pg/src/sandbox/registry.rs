//! `SandboxRegistry` over `sandbox.sandboxes` (S7.2). Queries are
//! parameterized; the sandbox tables have no append-only triggers.
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_sandbox::app::ports::SandboxRegistry;
use kyrbeis_sandbox::domain::error::SandboxError;
use sqlx::PgPool;

/// Deleting order that respects foreign keys: children first.
const DELETES: [&str; 6] = [
    "DELETE FROM sandbox.revisions WHERE ledger_id = $1",
    "DELETE FROM sandbox.digests WHERE ledger_id = $1",
    "DELETE FROM sandbox.blocks WHERE ledger_id = $1",
    "DELETE FROM sandbox.tables WHERE ledger_id = $1",
    "DELETE FROM sandbox.ledgers WHERE id = $1",
    "DELETE FROM sandbox.sandboxes WHERE ledger_id = $1",
];

#[derive(Clone)]
pub struct PgSandboxRegistry {
    pool: PgPool,
}

impl PgSandboxRegistry {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn store<E>(_: E) -> SandboxError {
    SandboxError::Store
}

impl SandboxRegistry for PgSandboxRegistry {
    async fn record(&self, l: &LedgerId, created_secs: u64) -> Result<(), SandboxError> {
        let secs = i64::try_from(created_secs).map_err(store)?;
        sqlx::query(
            "INSERT INTO sandbox.sandboxes (ledger_id, created_at_secs) VALUES ($1, $2) \
             ON CONFLICT (ledger_id) DO NOTHING",
        )
        .bind(l.as_str())
        .bind(secs)
        .execute(&self.pool)
        .await
        .map(|_| ())
        .map_err(store)
    }

    async fn expired(
        &self,
        created_before: u64,
        limit: u32,
    ) -> Result<Vec<LedgerId>, SandboxError> {
        let cutoff = i64::try_from(created_before).map_err(store)?;
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT ledger_id FROM sandbox.sandboxes WHERE created_at_secs < $1 \
             ORDER BY created_at_secs, ledger_id LIMIT $2",
        )
        .bind(cutoff)
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await
        .map_err(store)?;
        Ok(rows.into_iter().map(|r| LedgerId::new(r.0)).collect())
    }

    async fn delete(&self, l: &LedgerId) -> Result<(), SandboxError> {
        let mut tx = self.pool.begin().await.map_err(store)?;
        for sql in DELETES {
            sqlx::query(sql)
                .bind(l.as_str())
                .execute(&mut *tx)
                .await
                .map_err(store)?;
        }
        tx.commit().await.map_err(store)
    }
}
