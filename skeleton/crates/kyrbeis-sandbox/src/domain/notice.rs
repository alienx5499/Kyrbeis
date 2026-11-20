// Fixed texts and limits of the sandbox.

/// Shown to the visitor with every new sandbox ledger.
pub const NOTICE: &str = "This ledger is a throwaway. It is never anchored to Bitcoin and will be deleted within 24 hours. A database role with write rights can change rows; Kyrbeis detects such changes, it does not prevent them.";

/// Every sandbox ledger id starts with this prefix.
pub const ID_PREFIX: &str = "sandbox-";

/// A sandbox ledger older than this many seconds is purged.
pub const TTL_SECS: u64 = 86_400;

/// Most ledgers one purge pass deletes.
pub const PURGE_BATCH: u32 = 100;

/// Seconds between purge passes.
pub const PURGE_INTERVAL_SECS: u64 = 3600;
