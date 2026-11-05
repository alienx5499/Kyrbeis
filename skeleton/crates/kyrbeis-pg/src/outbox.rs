//! Outbox writes shared by the stores (PGJ-14) and `PgOutbox` poll and ack (PGJ-15).
use crate::error::store_err;
use crate::events::{decode_event, encode_event};
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{JournalEvent, LedgerId};
use sqlx::{PgConnection, PgPool, Row};

/// A pending outbox event with its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxEvent {
    pub id: i64,
    pub event: JournalEvent,
}

/// Reads pending events and acknowledges them. Holds a cloned pool only.
#[derive(Clone)]
pub struct PgOutbox {
    pool: PgPool,
}

impl PgOutbox {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// At most `limit` unacknowledged events of `kind`, by id ascending (PGJ-15.1, PGJ-15.2).
    pub async fn poll(&self, kind: &str, limit: u32) -> Result<Vec<OutboxEvent>, AppError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let rows = sqlx::query(
            "SELECT id, kind, payload::text AS payload FROM outbox \
             WHERE kind = $1 AND acked_at IS NULL ORDER BY id LIMIT $2",
        )
        .bind(kind)
        .bind(i64::from(limit))
        .fetch_all(&self.pool)
        .await
        .map_err(store_err)?;
        rows.iter()
            .map(|row| {
                let id: i64 = row.try_get("id").map_err(store_err)?;
                let kind: String = row.try_get("kind").map_err(store_err)?;
                let payload: String = row.try_get("payload").map_err(store_err)?;
                Ok(OutboxEvent {
                    id,
                    event: decode_event(&kind, &payload)?,
                })
            })
            .collect()
    }

    /// Marks an event acknowledged. A repeat or unknown id succeeds and changes nothing (PGJ-15.3, PGJ-15.4).
    pub async fn ack(&self, id: i64) -> Result<(), AppError> {
        sqlx::query("UPDATE outbox SET acked_at = now() WHERE id = $1 AND acked_at IS NULL")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(store_err)?;
        Ok(())
    }
}

/// Inserts events in slice order inside the caller's transaction, so ids follow the order given.
pub(crate) async fn insert_events(
    conn: &mut PgConnection,
    ledger: &LedgerId,
    events: &[JournalEvent],
) -> Result<(), AppError> {
    for event in events {
        let (kind, payload) = encode_event(event);
        sqlx::query("INSERT INTO outbox (ledger_id, kind, payload) VALUES ($1, $2, $3::jsonb)")
            .bind(ledger.as_str())
            .bind(kind)
            .bind(payload)
            .execute(&mut *conn)
            .await
            .map_err(store_err)?;
    }
    Ok(())
}
