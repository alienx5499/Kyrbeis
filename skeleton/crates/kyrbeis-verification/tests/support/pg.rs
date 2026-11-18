//! Postgres test helpers, a copy of the `kyrbeis-pg` `tests/common` skip rule.
//! Each test uses its own ledger id and shares no in-process state.
use kyrbeis_ledger::IdGenerator;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use sqlx::PgPool;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "../../../../test-support/require_db.rs"]
mod require_db;

/// Connects and migrates, or returns `None` after printing a skip notice.
/// Panics instead when `KYRBEIS_REQUIRE_DB=1` and the URL is unset.
pub async fn test_pool() -> Option<PgPool> {
    if !require_db::env_database_configured(&["DATABASE_URL"]) {
        return None;
    }
    let pool = kyrbeis_pg::connect(&require_db::database_url())
        .await
        .expect("connect to test database");
    kyrbeis_pg::migrate(&pool)
        .await
        .expect("migrate test database");
    Some(pool)
}

static COUNTER: AtomicU64 = AtomicU64::new(0);
static START: OnceLock<u128> = OnceLock::new();

fn start() -> u128 {
    *START.get_or_init(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    })
}

/// A ledger id unique across parallel processes and repeat runs.
pub fn fresh_ledger() -> LedgerId {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    LedgerId::new(format!("vtest-{}-{}-{n}", std::process::id(), start()))
}

/// Ledger ids from `fresh_ledger`; digest ids are UUID-shaped.
#[derive(Default)]
pub struct PgIds;

impl IdGenerator for PgIds {
    fn ledger_id(&self) -> LedgerId {
        fresh_ledger()
    }
    fn digest_id(&self) -> DigestId {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let s = start();
        DigestId::new(format!(
            "{:08x}-{:04x}-4000-8000-{:012x}",
            s as u32,
            std::process::id() & 0xffff,
            n
        ))
    }
}
