//! Advisory lock key for a ledger and the locked transaction helper (PGJ-9.1, PGJ-9.3).
use crate::error::store_err;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Transaction};
/// Big-endian `i64` of the first 8 bytes of the SHA-256 of the ledger id.
/// A pure function of the id, so it is the same in every process.
pub fn lock_key(ledger: &LedgerId) -> i64 {
    let d = Sha256::digest(ledger.as_str().as_bytes());
    let mut b = [0u8; 8];
    b.copy_from_slice(&d[..8]);
    i64::from_be_bytes(b)
}
/// Starts a transaction whose first statement takes the ledger's advisory lock.
/// The lock releases at commit or rollback; dropping the transaction rolls back.
pub(crate) async fn begin_locked(
    pool: &PgPool,
    ledger: &LedgerId,
) -> Result<Transaction<'static, Postgres>, AppError> {
    let mut tx = pool.begin().await.map_err(store_err)?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(lock_key(ledger))
        .execute(&mut *tx)
        .await
        .map_err(store_err)?;
    Ok(tx)
}
