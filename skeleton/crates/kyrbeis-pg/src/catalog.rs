//! Ledger ids the database holds, for the loops' catalog (design D2).
//! Read-only; a failure surfaces as a fixed store error, never the driver text.
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;
use sqlx::{PgPool, Row};

/// Holds a cloned pool and nothing else.
#[derive(Clone)]
pub struct PgCatalog {
    pool: PgPool,
}

impl PgCatalog {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Every ledger id, in ascending order.
    pub async fn list_ledger_ids(&self) -> Result<Vec<LedgerId>, AppError> {
        let failed = || AppError::Store("catalog read failed".to_string());
        let rows = sqlx::query("SELECT id FROM ledgers ORDER BY id")
            .fetch_all(&self.pool)
            .await
            .map_err(|_| failed())?;
        rows.iter()
            .map(|r| {
                r.try_get::<String, _>("id")
                    .map(LedgerId::new)
                    .map_err(|_| failed())
            })
            .collect()
    }
}
