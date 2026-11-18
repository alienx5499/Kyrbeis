//! Everything a run reads, gathered into one value so the rules stay pure.
use std::collections::BTreeMap;

use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionRecord, RevisionSeq};

/// What the header sources said about one Bitcoin height.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderOutcome {
    Found(BlockHeader),
    NotFound,
    Disagree,
    Unavailable,
}

/// The stored state of one ledger, the mirror, the headers and the time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationInputs {
    pub ledger: LedgerId,
    /// Revisions in port order.
    pub revisions: Vec<RevisionRecord>,
    /// Column `seq` of each stored row that could not be decoded.
    pub undecodable: Vec<RevisionSeq>,
    pub digests: Vec<(DigestId, Digest)>,
    /// Stored digest ids and mirror digest ids, with their anchor if any.
    pub anchors: BTreeMap<DigestId, Option<Anchor>>,
    /// Ascending by `tree_size`.
    pub mirror: Vec<MirrorEntry>,
    /// One outcome per Bitcoin height of a confirmed anchor.
    pub headers: BTreeMap<u64, HeaderOutcome>,
    /// `YYYY-MM-DDTHH:MM:SSZ`.
    pub now: String,
}
