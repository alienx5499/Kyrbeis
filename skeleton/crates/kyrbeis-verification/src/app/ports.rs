//! Read-only ports of the verification service. No write method exists here.
#![allow(async_fn_in_trait)]
use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionRecord, RevisionSeq};

/// Every stored revision of a ledger, in seq order, and the seq of each stored row
/// that could not be decoded.
pub trait JournalRead {
    async fn revisions(
        &self,
        l: &LedgerId,
    ) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError>;
}

/// Every stored digest of a ledger.
pub trait DigestRead {
    async fn digests(&self, l: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError>;
}

/// The stored anchors of the given digests, read at once; a digest with no
/// anchor is left out.
pub trait AnchorRead {
    async fn anchors(&self, ids: &[DigestId]) -> Result<Vec<Anchor>, AppError>;
}

/// Public mirror entries of a ledger, ascending by `tree_size`.
pub trait MirrorRead {
    async fn entries(&self, l: &LedgerId) -> Result<Vec<MirrorEntry>, AppError>;
}

/// The Bitcoin header at one height, if the source has it.
pub trait HeaderRead {
    async fn header(&self, h: u64) -> Result<Option<BlockHeader>, AppError>;
}
