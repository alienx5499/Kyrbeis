//! Shared fixtures for digest tests.
#![allow(dead_code)]
use std::collections::BTreeMap;

use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_hash::{Meta, Op, PreimageInput, canonical_preimage, leaf_hash};
use kyrbeis_ledger::Hash;
use kyrbeis_ledger::domain::journal::{
    Digest, DigestId, DocumentId, LedgerId, RevisionRecord, RevisionSeq, TableName, Version,
};
use kyrbeis_ledger::domain::merkle::MerkleTree;
use kyrbeis_verification::domain::TamperFinding as F;
use kyrbeis_verification::domain::VerificationInputs;

pub const DOC: &str = "00000000-0000-4000-8000-000000000001";

pub fn row(seq: u64) -> RevisionRecord {
    let canonical_bytes = canonical_preimage(&PreimageInput {
        v: 1,
        ledger: "l".to_string(),
        seq,
        block_height: 0,
        table: "t".to_string(),
        document_id: DOC.to_string(),
        version: seq,
        op: Op::Delete,
        meta: Meta {
            actor: "a".to_string(),
            reason: None,
            at: "2026-01-01T00:00:00Z".to_string(),
        },
        data: None,
    })
    .unwrap();
    RevisionRecord {
        seq: RevisionSeq(seq),
        table: TableName::new("t").unwrap(),
        document_id: DocumentId::new(DOC).unwrap(),
        version: Version(seq),
        leaf_hash: leaf_hash(&canonical_bytes),
        canonical_bytes,
        deleted: true,
    }
}

pub fn rows(n: u64) -> Vec<RevisionRecord> {
    (0..n).map(row).collect()
}

/// The true root over the first `size` rows.
pub fn root(size: u64) -> Hash {
    let leaves = rows(size).iter().map(|r| r.leaf_hash).collect();
    MerkleTree::from_leaves(leaves).root_at(size).unwrap()
}

pub fn id(size: u64) -> DigestId {
    DigestId::new(format!("d{size}"))
}

pub fn digest(size: u64, root: Hash) -> (DigestId, Digest) {
    (
        id(size),
        Digest {
            tip_seq: RevisionSeq(size.saturating_sub(1)),
            tree_size: size,
            root,
            issued_at: "2026-01-01T00:00:00Z".to_string(),
        },
    )
}

pub fn good(size: u64) -> (DigestId, Digest) {
    digest(size, root(size))
}

pub fn entry(size: u64, root: Hash) -> MirrorEntry {
    MirrorEntry {
        ledger: LedgerId::new("l".to_string()),
        digest_id: id(size),
        tree_size: size,
        root,
        issued_at: "2026-01-01T00:00:00Z".to_string(),
        ots: None,
    }
}

pub fn inputs(
    revisions: Vec<RevisionRecord>,
    digests: Vec<(DigestId, Digest)>,
    mirror: Vec<MirrorEntry>,
) -> VerificationInputs {
    VerificationInputs {
        ledger: LedgerId::new("l".to_string()),
        revisions,
        undecodable: Vec::new(),
        digests,
        anchors: BTreeMap::new(),
        mirror,
        headers: BTreeMap::new(),
        now: "2026-01-01T00:00:00Z".to_string(),
    }
}

pub fn mismatches_for(out: &[F], want: &DigestId) -> usize {
    out.iter()
        .filter(|f| matches!(f, F::DigestMismatch { digest_id, .. } if digest_id == want))
        .count()
}

pub fn injected(seq: u64) -> F {
    F::RevisionInjected {
        seq: RevisionSeq(seq),
    }
}
