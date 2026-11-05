//! In-memory adapters for tests and local runs.
pub mod calendar;
pub mod clock;
pub mod headers;
pub mod outbox;
pub mod store;

use kyrbeis_ledger::AppError;
use std::sync::{Mutex, MutexGuard};

/// Locks a mutex; a poisoned lock becomes `Store`.
pub(crate) fn lock<T>(m: &Mutex<T>) -> Result<MutexGuard<'_, T>, AppError> {
    m.lock()
        .map_err(|_| AppError::Store("lock poisoned".to_string()))
}
