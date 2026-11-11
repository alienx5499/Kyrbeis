// Ports of the sandbox: what the handlers need from storage and time.
// Native async fn in traits; handlers are generic, so no `dyn` is needed.
#![allow(async_fn_in_trait)]
use crate::domain::error::SandboxError;
use kyrbeis_ledger::Clock;
use kyrbeis_ledger::domain::journal::LedgerId;

/// A clock that also tells whole seconds since the Unix epoch.
pub trait SandboxClock: Clock {
    fn now_secs(&self) -> u64;
}

/// The list of sandbox ledgers and when each was created.
pub trait SandboxRegistry {
    async fn record(&self, l: &LedgerId, created_secs: u64) -> Result<(), SandboxError>;
    /// Ledgers created before `created_before`, oldest first, at most `limit`.
    async fn expired(&self, created_before: u64, limit: u32)
    -> Result<Vec<LedgerId>, SandboxError>;
    /// Removes the ledger from every table.
    async fn delete(&self, l: &LedgerId) -> Result<(), SandboxError>;
}

/// The Tamper_Update on one demo revision.
pub trait Tamperer {
    /// Returns the number of rows changed.
    async fn alter_demo_revision(&self, l: &LedgerId) -> Result<u64, SandboxError>;
}
