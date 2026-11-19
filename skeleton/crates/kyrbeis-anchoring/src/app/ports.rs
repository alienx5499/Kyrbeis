//! Ports of the anchoring application: what it needs from storage, the work
//! queue and Bitcoin headers. `Calendar` is `kyrbeis_ots::calendar::Calendar`
//! and `Clock` is `kyrbeis_ledger::Clock`.
#![allow(async_fn_in_trait)]
use super::error::AnchoringError;
use crate::domain::anchor::Anchor;
use crate::domain::state::BlockHeader;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId};

/// One digest waiting to be anchored, with the outbox event that announced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigestWork {
    pub outbox_id: i64,
    pub ledger: LedgerId,
    pub digest_id: DigestId,
    pub digest: Digest,
}

/// Queue of unacknowledged digest events, oldest first.
pub trait AnchorOutbox {
    async fn poll(&self, limit: u32) -> Result<Vec<DigestWork>, AnchoringError>;
    /// Idempotent.
    async fn ack(&self, outbox_id: i64) -> Result<(), AnchoringError>;
}

/// Storage of anchors with optimistic versioning.
pub trait AnchorStore {
    async fn get(&self, id: &DigestId) -> Result<Option<Anchor>, AnchoringError>;
    /// The stored anchors of `ids`; an id with no anchor is skipped. Stores
    /// that can should answer in one read.
    async fn get_many(&self, ids: &[DigestId]) -> Result<Vec<Anchor>, AnchoringError> {
        let mut found = Vec::with_capacity(ids.len());
        for id in ids {
            found.extend(self.get(id).await?);
        }
        Ok(found)
    }
    /// `None` inserts and requires `a.version == 0`. `Some(v)` updates only a
    /// row whose stored version is `v`. A mismatch or an existing row returns
    /// `AnchoringError::StoreConflict` and stores nothing.
    async fn save(&self, a: &Anchor, expected_version: Option<u64>) -> Result<(), AnchoringError>;
    /// Anchors in `Pending`, ordered by digest id.
    async fn list_pending(&self, limit: u32) -> Result<Vec<Anchor>, AnchoringError>;
    /// Latest `submitted_at` among the ledger's anchors, if any.
    async fn last_submitted_at(&self, ledger: &LedgerId) -> Result<Option<u64>, AnchoringError>;
}

/// Source of Bitcoin block headers.
pub trait BitcoinHeaders {
    /// `Ok(None)` when the source has no block at `height`.
    async fn header(&self, height: u64) -> Result<Option<BlockHeader>, AnchoringError>;
}
