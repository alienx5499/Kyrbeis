//! Purge pass (S7): delete expired sandbox ledgers. Without a sandbox
//! database the backend's purge is a no-op.
use crate::backend::Backend;
use kyrbeis_ledger::AppError;

/// One pass. A sandbox store error maps to `AppError::Store` with no detail,
/// so the runner logs the code `internal` only.
pub async fn pass(backend: &dyn Backend) -> Result<(), AppError> {
    backend
        .purge_sandboxes()
        .await
        .map_err(|_| AppError::Store("sandbox purge".into()))
}
