//! Postgres `Catalog` (design D2): reads the ledger ids the database holds.
//! Built only in `compose.rs`. Read-only; a failure surfaces as a fixed store
//! error, never the driver text.
use crate::catalog::Catalog;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;
use sqlx::{PgPool, Row};

#[derive(Clone)]
pub struct PgCatalog {
    pool: PgPool,
}

impl PgCatalog {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl Catalog for PgCatalog {
    async fn ledger_ids(&self) -> Result<Vec<LedgerId>, AppError> {
        let rows = sqlx::query("SELECT id FROM ledgers ORDER BY id")
            .fetch_all(&self.pool)
            .await
            .map_err(|_| AppError::Store("catalog read failed".to_string()))?;
        rows.iter()
            .map(|r| {
                r.try_get::<String, _>("id")
                    .map(LedgerId::new)
                    .map_err(|_| AppError::Store("catalog read failed".to_string()))
            })
            .collect()
    }
}
