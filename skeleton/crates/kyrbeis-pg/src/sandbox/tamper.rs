//! The Tamper_Update on the sandbox Demo_Ledger (S2.1-S2.4).
//!
//! `$1` is the only bind: the id the service just created. No request input
//! reaches the SQL. The `position` guard makes a no-match return 0 rows.
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_sandbox::app::ports::Tamperer;
use kyrbeis_sandbox::domain::error::SandboxError;
use sqlx::PgPool;

pub const TAMPER_SQL: &str = "UPDATE sandbox.revisions \
SET canonical_bytes = convert_to(replace(convert_from(canonical_bytes, 'UTF8'), \
'\"amount\":\"1250000\"', '\"amount\":\"9250000\"'), 'UTF8') \
WHERE ledger_id = $1 AND seq = 1 \
AND position('\"amount\":\"1250000\"' IN convert_from(canonical_bytes, 'UTF8')) > 0";

/// Runs `TAMPER_SQL` on the restricted tamper pool.
#[derive(Clone)]
pub struct PgTamperer {
    pool: PgPool,
}

impl PgTamperer {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl Tamperer for PgTamperer {
    async fn alter_demo_revision(&self, l: &LedgerId) -> Result<u64, SandboxError> {
        sqlx::query(TAMPER_SQL)
            .bind(l.as_str())
            .execute(&self.pool)
            .await
            .map(|r| r.rows_affected())
            .map_err(|_| SandboxError::Store)
    }
}

#[cfg(test)]
mod tests {
    use super::TAMPER_SQL;
    use kyrbeis_sandbox::domain::demo::{ORIGINAL_AMOUNT, TAMPERED_AMOUNT};

    #[test]
    fn tamper_sql_names_both_demo_amounts() {
        assert!(TAMPER_SQL.contains(&format!("\"amount\":\"{ORIGINAL_AMOUNT}\"")));
        assert!(TAMPER_SQL.contains(&format!("\"amount\":\"{TAMPERED_AMOUNT}\"")));
    }

    #[test]
    fn tamper_sql_has_one_bind() {
        assert!(TAMPER_SQL.contains("$1"));
        assert!(!TAMPER_SQL.contains("$2"));
    }
}
