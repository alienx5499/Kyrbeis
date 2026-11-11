//! Postgres adapters for the sandbox ports.
//!
//! The sandbox lives in schema `sandbox`. Every store query uses unqualified
//! table names, so a pool whose sessions run `SET search_path TO sandbox`
//! reuses the real stores unchanged (S1.5). URLs are never logged.
mod journal;
mod registry;
pub mod tamper;

pub use journal::{SandboxDigests, SandboxJournal};
pub use registry::PgSandboxRegistry;
pub use tamper::PgTamperer;

use kyrbeis_ledger::AppError;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

fn pool_error() -> AppError {
    AppError::Store("database error".into())
}

/// Connects with `DATABASE_URL`; every session runs `SET search_path TO sandbox`.
pub async fn connect_sandbox_schema() -> Result<PgPool, AppError> {
    let url = std::env::var("DATABASE_URL")
        .map_err(|_| AppError::Store("DATABASE_URL is not set".into()))?;
    PgPoolOptions::new()
        .max_connections(4)
        .after_connect(|conn, _meta| {
            Box::pin(async move {
                sqlx::query("SET search_path TO sandbox")
                    .execute(conn)
                    .await
                    .map(|_| ())
            })
        })
        .connect(&url)
        .await
        .map_err(|_| pool_error())
}

/// A lazy pool of at most two connections to `url`. Nothing connects until
/// the first query, so a wrong URL fails on use and not at startup.
pub fn connect_url(url: &str) -> Result<PgPool, AppError> {
    PgPoolOptions::new()
        .max_connections(2)
        .connect_lazy(url)
        .map_err(|_| pool_error())
}
