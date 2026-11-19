//! Postgres adapter for the `JournalStore` and `DigestStore` ports of `kyrbeis-ledger`.
//!
//! # Local start
//!
//! ```text
//! docker compose -f skeleton/docker-compose.yml up -d
//! export DATABASE_URL="postgres://$KYRBEIS_PG_USER:$KYRBEIS_PG_PASSWORD@127.0.0.1:5433/kyrbeis_test"
//! cargo test -p kyrbeis-pg
//! ```
//!
//! `KYRBEIS_PG_USER` and `KYRBEIS_PG_PASSWORD` are the same variables the
//! compose file reads; see its placeholder defaults for a throwaway container.
//! The container binds loopback only and keeps no state on disk. Without
//! `DATABASE_URL`, database tests skip.
//!
//! # Honest limit
//!
//! Append-only triggers make ordinary SQL edits fail, which helps detect
//! tampering. A superuser or table owner can disable a trigger, edit rows and
//! re-enable it. Such changes are found by verification against stored digests
//! and, once confirmed, anchors; this crate does not prevent them.
//!
//! # Anchor triggers
//!
//! The anchor triggers in migration 0002 reject changes to confirmed anchors
//! and changes to an anchor's root. A superuser or table owner can disable
//! these triggers, and verification finds such tampering.
//!
//! Kyrbeis detects tampering and does not prevent it. History cannot be
//! rewritten without being detected once its anchor is confirmed.

mod anchor_outbox;
mod anchors;
mod block;
mod catalog;
mod digests;
mod error;
mod events;
mod hex;
mod journal;
mod lock;
mod outbox;
mod rows;
pub mod sandbox;

pub use anchor_outbox::PgAnchorOutbox;
pub use anchors::PgAnchorStore;
pub use catalog::PgCatalog;
pub use digests::PgDigestStore;
pub use journal::PgJournalStore;
pub use outbox::{OutboxEvent, PgOutbox};

use kyrbeis_ledger::AppError;
use sqlx::postgres::PgPoolOptions;
use sqlx::{Connection, PgPool};
use std::time::Duration;

/// A connection idle this long may have been closed by the server (Neon
/// suspends idle computes), so it is pinged before use.
const PING_WHEN_IDLE: Duration = Duration::from_secs(30);

/// Pool options shared by every pool: no ping on each acquire (one round trip
/// per query saved), only on a connection idle for `PING_WHEN_IDLE` or more.
pub(crate) fn pool_options() -> PgPoolOptions {
    PgPoolOptions::new()
        .test_before_acquire(false)
        .before_acquire(|conn, meta| {
            Box::pin(async move {
                if meta.idle_for < PING_WHEN_IDLE {
                    return Ok(true);
                }
                conn.ping().await.map(|()| true)
            })
        })
}

/// Connects to the database at `url`. The caller reads the URL.
pub async fn connect(url: &str) -> Result<PgPool, AppError> {
    pool_options().connect(url).await.map_err(error::store_err)
}

/// Applies pending migrations. A second run changes nothing.
pub async fn migrate(pool: &PgPool) -> Result<(), AppError> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|_| AppError::Store("migration failed".into()))
}

/// Pure helpers re-exported for this crate's integration tests only.
#[doc(hidden)]
pub mod __test_support {
    pub use crate::events::{decode_event, encode_event};
    pub use crate::hex::{decode_hash, encode_hash};
    pub use crate::lock::lock_key;
    pub use crate::rows::{
        RevisionRow, document_from_db, hash_from_db, i64_to_db, table_from_db, u64_from_db,
    };
}
