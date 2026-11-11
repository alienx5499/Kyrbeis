// Command: delete sandbox ledgers older than the time to live.
use super::ports::{SandboxClock, SandboxRegistry};
use crate::domain::error::SandboxError;
use crate::domain::notice::{PURGE_BATCH, TTL_SECS};

/// Deletes up to `PURGE_BATCH` expired ledgers, oldest first. Every delete is
/// tried; the first error is returned after the last attempt.
pub async fn purge_expired_sandboxes<R: SandboxRegistry, K: SandboxClock>(
    registry: &R,
    clock: &K,
) -> Result<(), SandboxError> {
    let cutoff = clock.now_secs().saturating_sub(TTL_SECS);
    let mut first = None;
    for id in registry.expired(cutoff, PURGE_BATCH).await? {
        if let Err(e) = registry.delete(&id).await {
            first.get_or_insert(e);
        }
    }
    first.map_or(Ok(()), Err)
}
