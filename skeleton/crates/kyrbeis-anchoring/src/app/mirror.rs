//! Port for the public mirror: digests and anchor receipts kept outside the
//! database.
#![allow(async_fn_in_trait)]
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ledger::{AppError, Hash};

/// One mirrored digest, with its OpenTimestamps proof once known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MirrorEntry {
    pub ledger: LedgerId,
    pub digest_id: DigestId,
    pub tree_size: u64,
    pub root: Hash,
    pub issued_at: String,
    pub ots: Option<Vec<u8>>,
}

/// Append-only store of digests outside the database.
pub trait Mirror {
    async fn publish(&self, entry: &MirrorEntry) -> Result<(), AppError>;
    /// Entries of `ledger`, ascending by `tree_size`.
    async fn entries(&self, ledger: &LedgerId) -> Result<Vec<MirrorEntry>, AppError>;
}
