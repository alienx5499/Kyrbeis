//! The Port: everything the application layer needs from the ledger and from the line source.
//! Traits and plain data only. No IO, no HTTP types, no secrets (W10.1).
use std::fmt;

use crate::domain::{AgentAction, PathField, SessionState, UtcSeconds};

/// Identifier of the ledger this Witness writes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerId(pub String);

/// One line of the local journal, without its trailing newline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawLine(pub String);

/// The session index document: the ordered session ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexDoc {
    pub version: u64,
    pub sessions: Vec<String>,
}

/// A stored agent session document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionDoc {
    pub version: u64,
    pub state: SessionState,
    pub started_at: String,
    pub stopped_at: Option<String>,
    pub actions: Vec<String>,
}

/// One action to store. `id` is the action UUID, `line_id` the 64-hex SHA-256 of its Line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRecord {
    pub id: String,
    pub line_id: String,
    pub action: AgentAction,
}

/// Actions, their session and the index entry, committed together or not at all.
/// `index_version` is `None` only while no index exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCommit {
    pub session_id: String,
    pub started_at: UtcSeconds,
    pub actions: Vec<ActionRecord>,
    pub index_version: Option<u64>,
}

/// Marks a session stopped, guarded by the session version last read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopCommit {
    pub session_id: String,
    pub expected_version: u64,
    pub stopped_at: UtcSeconds,
}

/// The two tables a Witness ledger holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Table {
    Sessions,
    Actions,
}

/// What a digest request did. Both outcomes mean "a digest covers the journal now".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestOutcome {
    Issued,
    /// A digest at the current size already existed (for example from the digest loop).
    AlreadyCovered,
}

/// Why a ledger call failed. Holds no token, URL or message from the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    Unreachable,
    /// The ledger refused the request; the string is its error code.
    Rejected(String),
    Conflict,
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PortError::Unreachable => write!(f, "ledger unreachable"),
            PortError::Rejected(code) => write!(f, "ledger rejected: {code}"),
            PortError::Conflict => write!(f, "ledger conflict"),
        }
    }
}

impl std::error::Error for PortError {}

/// The line source could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SourceError;

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot read lines")
    }
}

impl std::error::Error for SourceError {}

/// Where replay reads Lines from, in file order.
pub trait LineSource {
    fn lines(&self) -> Result<Vec<RawLine>, SourceError>;
}

/// The ledger as the application layer sees it. Commands return `()` or an id; queries never write.
#[allow(async_fn_in_trait)] // used only inside this workspace; no Send bound needed
pub trait Port {
    /// Command: create a new ledger and return its id (W6.1).
    async fn create_ledger(&self) -> Result<LedgerId, PortError>;
    /// Command: create `table` in `ledger`; an existing table counts as created (W6.2).
    async fn create_table(&self, ledger: &LedgerId, table: Table) -> Result<(), PortError>;
    /// Query: does an action document with this id exist?
    async fn has_action(&self, id: &str) -> Result<bool, PortError>;
    /// Query: the session index, `None` when absent.
    async fn read_index(&self) -> Result<Option<IndexDoc>, PortError>;
    /// Query: a session document, `None` when absent.
    async fn read_session(&self, id: &str) -> Result<Option<SessionDoc>, PortError>;
    /// Command: write actions, session and index in one block (W6.4).
    async fn commit_session(&self, c: SessionCommit) -> Result<(), PortError>;
    /// Command: stop a session (W6.5).
    async fn commit_stop(&self, s: StopCommit) -> Result<(), PortError>;
    /// Command: digest the whole journal. The ledger keeps one digest per size, so when one
    /// already covers the current size the reply is `AlreadyCovered`, not an error.
    async fn issue_digest(&self) -> Result<DigestOutcome, PortError>;
}
/// Re-checks a path read from the local journal before it is published (T2).
/// The adapter reads the disk; the application layer only asks.
pub trait PathCheck {
    fn check(&self, raw: &str) -> PathField;
}
