//! The only file with Kyrbeis API JSON shapes (I8.2). Plain serde types and their
//! conversion to port types. No IO.
use crate::app::port::{AnchorView, DigestView, InclusionView, RevisionView, Stored, Write};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize)]
pub struct CreateLedgerBody<'a> {
    pub name: &'a str,
}

#[derive(Serialize)]
pub struct CreateTableBody<'a> {
    pub name: &'a str,
}

#[derive(Deserialize)]
pub struct IdReply {
    pub id: String,
}

/// One write of a block. The op is always `put`: there is no delete (I5.3).
#[derive(Serialize)]
pub struct WireWrite<'a> {
    pub table: &'a str,
    pub document_id: &'a str,
    pub op: &'static str,
    pub data: &'a Value,
    pub actor: &'a str,
    pub reason: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_version: Option<u64>,
}

#[derive(Serialize)]
pub struct BlockBody<'a> {
    pub writes: Vec<WireWrite<'a>>,
}

pub fn block_body(writes: &[Write]) -> BlockBody<'_> {
    BlockBody {
        writes: writes
            .iter()
            .map(|w| WireWrite {
                table: &w.table,
                document_id: &w.document_id,
                op: "put",
                data: &w.data,
                actor: &w.actor,
                reason: &w.reason,
                expected_version: w.expected_version,
            })
            .collect(),
    }
}

#[derive(Deserialize)]
pub struct ErrorReply {
    pub error: String,
}

#[derive(Deserialize)]
struct Canonical {
    data: Value,
}

#[derive(Deserialize)]
pub struct DocumentReply {
    version: u64,
    seq: u64,
    canonical: Canonical,
}

impl From<DocumentReply> for Stored {
    fn from(d: DocumentReply) -> Self {
        Stored {
            version: d.version,
            seq: d.seq,
            data: d.canonical.data,
        }
    }
}

#[derive(Deserialize)]
pub struct RevisionReply {
    version: u64,
    seq: u64,
    leaf_hash: String,
    canonical: Value,
}

impl From<RevisionReply> for RevisionView {
    fn from(r: RevisionReply) -> Self {
        RevisionView {
            version: r.version,
            seq: r.seq,
            leaf_hash: r.leaf_hash,
            canonical: r.canonical,
        }
    }
}

#[derive(Deserialize)]
pub struct DigestReply {
    id: String,
    tip_seq: u64,
    tree_size: u64,
    root: String,
}

impl From<DigestReply> for DigestView {
    fn from(d: DigestReply) -> Self {
        DigestView {
            id: d.id,
            tip_seq: d.tip_seq,
            tree_size: d.tree_size,
            root: d.root,
        }
    }
}

#[derive(Deserialize)]
pub struct InclusionReply {
    tree_size: u64,
    leaf_hash: String,
    path: Vec<String>,
    #[serde(default)]
    root: String,
}

impl InclusionReply {
    /// `seq` is the revision the caller asked about. The server may omit the root;
    /// the digest list holds it.
    pub fn into_view(self, seq: u64) -> InclusionView {
        InclusionView {
            seq,
            leaf_hash: self.leaf_hash,
            tree_size: self.tree_size,
            root: self.root,
            path: self.path,
        }
    }
}

#[derive(Deserialize)]
pub struct AnchorReply {
    state: String,
    #[serde(default)]
    bitcoin_height: Option<u64>,
    #[serde(default)]
    bitcoin_block_hash: Option<String>,
    #[serde(default)]
    proof_hex: Option<String>,
}

impl From<AnchorReply> for AnchorView {
    fn from(a: AnchorReply) -> Self {
        AnchorView {
            state: a.state,
            bitcoin_height: a.bitcoin_height,
            bitcoin_block_hash: a.bitcoin_block_hash,
            proof_hex: a.proof_hex,
        }
    }
}
