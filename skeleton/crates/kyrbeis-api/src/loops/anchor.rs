//! Anchor pass (LOOP-2): `AnchorWorker::tick`, then mirror sync. The backend
//! owns the worker; see `impl_backend!`.
use crate::backend::{AnchorPass, Backend};
use kyrbeis_ledger::AppError;

pub async fn pass(backend: &dyn Backend) -> Result<AnchorPass, AppError> {
    backend.anchor_pass().await
}
