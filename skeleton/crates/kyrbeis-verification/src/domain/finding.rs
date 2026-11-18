//! What a run can find, and what it could not check.
use kyrbeis_ledger::Hash;
use kyrbeis_ledger::domain::journal::{DigestId, DocumentId, RevisionSeq, TableName, Version};

/// A result naming exactly where history no longer matches. The variant order
/// is the finding kind order used to sort a report.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TamperFinding {
    RevisionAltered {
        seq: RevisionSeq,
        table: TableName,
        document_id: DocumentId,
        version: Version,
        expected_leaf: Hash,
        actual_leaf: Hash,
    },
    RevisionMissing {
        seq: RevisionSeq,
    },
    RevisionInjected {
        seq: RevisionSeq,
    },
    DigestMismatch {
        digest_id: DigestId,
        expected_root: Hash,
        actual_root: Hash,
    },
    DigestMissing {
        tree_size: u64,
    },
    TipRegressed {
        mirrored_size: u64,
        stored_size: u64,
    },
    AnchorMismatch {
        digest_id: DigestId,
        bitcoin_height: u64,
    },
    AnchorMissing {
        digest_id: DigestId,
    },
    /// A stored row that cannot be decoded (for example a document id that is not a
    /// lowercase UUID). Named by its column `seq` (T14.1).
    RevisionUndecodable {
        seq: RevisionSeq,
    },
}

/// Why an anchor could not be checked against Bitcoin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncompleteReason {
    HeadersDisagree,
    HeadersUnavailable,
    HeaderNotFound,
}

/// One anchor check that did not finish. It is not a finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncompleteCheck {
    pub digest_id: DigestId,
    pub bitcoin_height: u64,
    pub reason: IncompleteReason,
}
