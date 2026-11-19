//! The Port: everything the application layer needs from the ledger.
//! Traits and plain data only. No IO, no HTTP types, no secrets (I13.4, I15.1).
use serde_json::Value;

/// A document as stored: its version (from 0), the journal seq of that revision and its data.
#[derive(Debug, Clone, PartialEq)]
pub struct Stored {
    pub version: u64,
    pub seq: u64,
    pub data: Value,
}

/// One put in a block. There is no delete variant: invoices are cancelled, never deleted (I5.3).
/// `expected_version` is `None` only when the document must not exist yet.
#[derive(Debug, Clone, PartialEq)]
pub struct Write {
    pub table: String,
    pub document_id: String,
    pub data: Value,
    pub actor: String,
    pub reason: String,
    pub expected_version: Option<u64>,
}

/// One revision of a document, as read back from its history.
#[derive(Debug, Clone, PartialEq)]
pub struct RevisionView {
    pub version: u64,
    pub seq: u64,
    pub leaf_hash: String,
    pub canonical: Value,
}

/// A stored digest of the journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigestView {
    pub id: String,
    pub tip_seq: u64,
    pub tree_size: u64,
    pub root: String,
}

/// An inclusion proof of one revision against one digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InclusionView {
    pub seq: u64,
    pub leaf_hash: String,
    pub tree_size: u64,
    pub root: String,
    pub path: Vec<String>,
}

/// The Bitcoin anchor of a digest, as reported. Confirmation fields are set only when confirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchorView {
    pub state: String,
    pub bitcoin_height: Option<u64>,
    pub bitcoin_block_hash: Option<String>,
    pub proof_hex: Option<String>,
}

/// Why a ledger call failed. Holds no token and no URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    Unreachable,
    Rejected(String),
    Conflict,
}

/// What a digest request did. Both outcomes mean "a digest covers the journal now".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestOutcome {
    Issued,
    /// A digest at the current size already existed (for example from the digest loop).
    AlreadyCovered,
}

/// The ledger, as the application layer sees it.
#[allow(async_fn_in_trait)]
pub trait Port {
    /// Command: returns the new ledger id.
    async fn create_ledger(&self, name: &str) -> Result<String, PortError>;
    /// Command: create table `name` in `ledger`; an existing table counts as created.
    async fn create_table(&self, ledger: &str, name: &str) -> Result<(), PortError>;
    /// Query: `None` when the document does not exist.
    async fn read(&self, table: &str, id: &str) -> Result<Option<Stored>, PortError>;
    /// Command: all writes form one block, committed all or nothing.
    async fn commit(&self, writes: Vec<Write>) -> Result<(), PortError>;
    /// Query: every revision of a document, oldest first.
    async fn history(&self, table: &str, id: &str) -> Result<Vec<RevisionView>, PortError>;
    /// Query: every stored digest.
    async fn digests(&self) -> Result<Vec<DigestView>, PortError>;
    /// Command: digest the whole journal. One digest per size: when one already covers the
    /// current size the reply is `AlreadyCovered`, not an error.
    async fn issue_digest(&self) -> Result<DigestOutcome, PortError>;
    /// Query: inclusion proof of the revision at `seq` against a digest.
    async fn inclusion(&self, seq: u64, digest_id: &str) -> Result<InclusionView, PortError>;
    /// Query: `None` when the digest has no anchor row yet.
    async fn anchor(&self, digest_id: &str) -> Result<Option<AnchorView>, PortError>;
}
