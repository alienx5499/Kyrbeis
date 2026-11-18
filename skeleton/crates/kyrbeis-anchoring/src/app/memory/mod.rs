//! In-memory adapters for tests and local runs.
pub mod calendar;
pub mod clock;
pub mod headers;
pub mod outbox;
pub mod store;

use crate::app::error::AnchoringError;
use std::sync::{Mutex, MutexGuard};

/// Locks a mutex; a poisoned lock becomes `Store`.
pub(crate) fn lock<T>(m: &Mutex<T>) -> Result<MutexGuard<'_, T>, AnchoringError> {
    m.lock()
        .map_err(|_| AnchoringError::Port("lock poisoned".to_string()))
}
