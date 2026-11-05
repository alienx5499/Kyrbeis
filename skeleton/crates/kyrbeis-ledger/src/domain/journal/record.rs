// What the journal stores and emits after a commit.
use super::ids::{BlockHeight, DocumentId, RevisionSeq, TableName, Version};
use crate::domain::merkle::Hash;

/// One stored revision. `deleted` is outside the preimage and the leaf hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionRecord {
    pub seq: RevisionSeq,
    pub table: TableName,
    pub document_id: DocumentId,
    pub version: Version,
    pub canonical_bytes: Vec<u8>,
    pub leaf_hash: Hash,
    pub deleted: bool,
}

/// A fingerprint of every revision up to a tip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Digest {
    pub tip_seq: RevisionSeq,
    pub tree_size: u64,
    pub root: Hash,
    pub issued_at: String,
}

/// An outbox event, stored in the call that stores the data it describes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalEvent {
    TableCreated {
        table: TableName,
    },
    BlockCommitted {
        height: BlockHeight,
        first_seq: RevisionSeq,
        last_seq: RevisionSeq,
    },
    RevisionAppended {
        seq: RevisionSeq,
        table: TableName,
        document_id: DocumentId,
        version: Version,
        leaf_hash: Hash,
    },
    DigestCreated {
        digest: Digest,
    },
}

/// The revisions committed together, all or nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommittedBlock {
    pub height: BlockHeight,
    pub first_seq: RevisionSeq,
    pub last_seq: RevisionSeq,
    pub revisions: Vec<RevisionRecord>,
    pub events: Vec<JournalEvent>,
}
