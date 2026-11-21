//! Anchor pass (LOOP-2): `AnchorWorker::tick`, then mirror sync. The backend
//! owns the worker; see `impl_backend!`.
use crate::backend::{AnchorPass, Backend};
use kyrbeis_ledger::AppError;

pub async fn pass(backend: &dyn Backend) -> Result<AnchorPass, AppError> {
    let done = backend.anchor_pass().await?;
    log_pass(&done);
    Ok(done)
}

/// One stderr line per failed anchor attempt, then the pass summary. The
/// lines hold digest ids, steps and fixed error kinds only. `eprintln` blocks
/// briefly, which is fine at a few lines every 15 minutes.
pub fn log_pass(done: &AnchorPass) {
    for f in &done.tick.failures {
        eprintln!("kyrbeis-api: {f}");
    }
    eprintln!("kyrbeis-api: {}", done.tick.summary());
}
