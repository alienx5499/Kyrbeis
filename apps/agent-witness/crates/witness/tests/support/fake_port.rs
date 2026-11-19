//! In-memory fake `Port` that enforces the real ledger contract (design: "Ledger_Adapter mapping").
//!
//! # Contract that tasks 7.2 (`app/port.rs`) and 7.3 (`app/replay.rs`) must follow
//!
//! `witness::app::port` (async fn in trait, no `async_trait`):
//! - `struct LedgerId(pub String)`; `struct RawLine(pub String)` (one line, no trailing newline).
//! - `struct IndexDoc { pub version: u64, pub sessions: Vec<String> }`.
//! - `struct SessionDoc { pub version: u64, pub state: SessionState, pub started_at: String,
//!    pub stopped_at: Option<String>, pub actions: Vec<String> }`.
//! - `struct ActionRecord { pub id: String, pub line_id: String, pub action: AgentAction }`
//!   (`id` is the action UUID, `line_id` the 64-hex SHA-256).
//! - `struct SessionCommit { pub session_id: String, pub started_at: UtcSeconds,
//!    pub actions: Vec<ActionRecord>, pub index_version: Option<u64> }`.
//! - `struct StopCommit { pub session_id: String, pub expected_version: u64, pub stopped_at: UtcSeconds }`.
//! - `enum PortError { Unreachable, Rejected(String), Conflict }`: Clone, Debug, PartialEq, Eq.
//! - `struct SourceError`; `trait LineSource { fn lines(&self) -> Result<Vec<RawLine>, SourceError>; }`.
//! - `trait Port`: `create_ledger`, `create_table`, `has_action(&str)`, `read_index`, `read_session(&str)`, `commit_session`,
//!   `commit_stop`, exactly as in the design. All derive Clone, Debug, PartialEq (Eq where possible).
//!
//! `witness::app::replay`:
//! - `async fn replay(port: &impl Port, source: &impl LineSource, paths: &impl PathCheck, now: &dyn Fn() -> UtcSeconds)
//!    -> Result<ReplayReport, ReplayFailure>`.
//! - `ReplayReport { pub read, pub sent, pub present, pub invalid: usize }` (Clone, Debug, PartialEq, Eq).
//!   `read` is every line the source returned, counted before any ledger call, so
//!   `read == sent + present + invalid` on success. `sent` counts Lines committed (stopped sessions).
//!   `render()` returns exactly `"Lines read: R\nSent: S\nAlready present: P\nInvalid: I\n"`.
//! - `ReplayFailure { pub cause: ReplayCause, pub report: ReplayReport }` (the partial report);
//!   `ReplayCause::{Source(SourceError), Port(PortError)}`.
//!   `ReplayFailure::render()` is `"replay failed: <cause>\n"` plus the report text, where the cause
//!   reads `ledger unreachable`, `ledger rejected: <code>`, `ledger conflict` or `cannot read lines`.
//! - `fn exit_code(r: &Result<ReplayReport, ReplayFailure>) -> i32`: 0 on `Ok`, 1 on `Err`.
//!
//! Behaviour the fake and the tests fix:
//! - `now()` is the `started_at` of every new session and the `stopped_at` of every stop.
//! - Chunks of 1000 new Lines in file order; each chunk is `commit_session` (actions, session, index
//!   in one block) and then `commit_stop`. Before new Lines, the last indexed session is stopped
//!   when it is `Started` and every action it names exists (W2.4).
//! - Every second session, and the last one, is followed by `issue_digest`; a replay with no
//!   new Lines asks for none.
//! - Ids come from `witness::domain::ids`: `action_uuid(line bytes)`, `session_uuid(line_id of the
//!   first new Line of the chunk)`, `INDEX_UUID` is not used by the fake (it holds one index).
//!
//! Fake rules: a write to an existing action or session id is `Conflict` (create-only); the index
//! write needs `index_version == current version` (`None` only while no index exists); a stop needs
//! `expected_version == current version`; a missing document reads as `None`. A block is validated
//! first and applied only when every write is valid, so a failure leaves the ledger unchanged.

use std::collections::BTreeMap;
use std::sync::Mutex;

use witness::app::port::{
    ActionRecord, DigestOutcome, IndexDoc, LedgerId, Port, PortError, SessionCommit, SessionDoc,
    StopCommit, Table,
};
use witness::domain::SessionState;

/// A copy of everything stored, for before/after comparison.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub actions: BTreeMap<String, ActionRecord>,
    pub sessions: BTreeMap<String, SessionDoc>,
    pub index: Option<IndexDoc>,
    pub revisions: usize,
}

#[derive(Default)]
struct State {
    stored: Option<Snapshot>,
    session_commit_calls: usize,
    digests: Vec<usize>,
    fail_after: Option<(usize, PortError)>,
    /// The digest loop always got there first: every size is already covered.
    loop_wins: bool,
    has_action_calls: usize,
    document_reads: usize,
}

#[derive(Default)]
pub struct FakePort {
    state: Mutex<State>,
}

fn empty() -> Snapshot {
    Snapshot {
        actions: BTreeMap::new(),
        sessions: BTreeMap::new(),
        index: None,
        revisions: 0,
    }
}

impl FakePort {
    pub fn new() -> Self {
        Self::default()
    }

    /// After `n` successful `commit_session` calls, every later one fails with `err`.
    pub fn fail_session_commits_after(&self, n: usize, err: PortError) {
        self.state.lock().unwrap().fail_after = Some((n, err));
    }

    pub fn snapshot(&self) -> Snapshot {
        self.state
            .lock()
            .unwrap()
            .stored
            .clone()
            .unwrap_or_else(empty)
    }

    /// A digest loop beats replay to every size, so `issue_digest` finds it covered.
    pub fn digest_loop_wins(&self) {
        self.state.lock().unwrap().loop_wins = true;
    }

    /// Number of `has_action` queries (one HTTP GET each in the real adapter).
    pub fn has_action_calls(&self) -> usize {
        self.state.lock().unwrap().has_action_calls
    }

    /// Number of document reads of any kind: `has_action`, `read_index`, `read_session`.
    pub fn document_reads(&self) -> usize {
        self.state.lock().unwrap().document_reads
    }

    /// The revision count each digest covered, in issue order.
    pub fn digests(&self) -> Vec<usize> {
        self.state.lock().unwrap().digests.clone()
    }

    /// Number of revisions ever written: one per action, session write, index write and stop.
    pub fn revisions(&self) -> usize {
        self.snapshot().revisions
    }
}

impl Port for FakePort {
    async fn create_ledger(&self) -> Result<LedgerId, PortError> {
        Ok(LedgerId("fake-ledger".to_string()))
    }

    async fn create_table(&self, _ledger: &LedgerId, _table: Table) -> Result<(), PortError> {
        Ok(())
    }

    async fn has_action(&self, id: &str) -> Result<bool, PortError> {
        let mut st = self.state.lock().unwrap();
        st.has_action_calls += 1;
        st.document_reads += 1;
        Ok(st
            .stored
            .as_ref()
            .is_some_and(|s| s.actions.contains_key(id)))
    }

    async fn read_index(&self) -> Result<Option<IndexDoc>, PortError> {
        self.state.lock().unwrap().document_reads += 1;
        Ok(self.snapshot().index)
    }

    async fn read_session(&self, id: &str) -> Result<Option<SessionDoc>, PortError> {
        self.state.lock().unwrap().document_reads += 1;
        Ok(self.snapshot().sessions.get(id).cloned())
    }

    async fn commit_session(&self, c: SessionCommit) -> Result<(), PortError> {
        let mut st = self.state.lock().unwrap();
        st.session_commit_calls += 1;
        if let Some((n, err)) = st.fail_after.clone()
            && st.session_commit_calls > n
        {
            return Err(err);
        }
        let mut snap = st.stored.clone().unwrap_or_else(empty);
        let mut seen = std::collections::BTreeSet::new();
        let dup = c
            .actions
            .iter()
            .any(|a| snap.actions.contains_key(&a.id) || !seen.insert(&a.id));
        if dup || snap.sessions.contains_key(&c.session_id) {
            return Err(PortError::Conflict);
        }
        if snap.index.as_ref().map(|i| i.version) != c.index_version {
            return Err(PortError::Conflict);
        }
        let ids: Vec<String> = c.actions.iter().map(|a| a.id.clone()).collect();
        snap.revisions += c.actions.len() + 2;
        for a in c.actions {
            snap.actions.insert(a.id.clone(), a);
        }
        snap.sessions.insert(
            c.session_id.clone(),
            SessionDoc {
                // Like the real API, a new document's first revision is version 0.
                version: 0,
                state: SessionState::Started,
                started_at: c.started_at.as_str().to_string(),
                stopped_at: None,
                actions: ids,
            },
        );
        match snap.index.as_mut() {
            Some(index) => {
                index.version += 1;
                index.sessions.push(c.session_id);
            }
            None => {
                snap.index = Some(IndexDoc {
                    version: 0,
                    sessions: vec![c.session_id],
                })
            }
        }
        st.stored = Some(snap);
        Ok(())
    }

    async fn issue_digest(&self) -> Result<DigestOutcome, PortError> {
        let mut st = self.state.lock().unwrap();
        let size = st.stored.as_ref().map_or(0, |s| s.revisions);
        if size == 0 {
            return Err(PortError::Rejected("empty_ledger".to_string()));
        }
        // Like the real API: one digest per tree size; a second is reported as covered.
        if st.loop_wins || st.digests.last() == Some(&size) {
            return Ok(DigestOutcome::AlreadyCovered);
        }
        st.digests.push(size);
        Ok(DigestOutcome::Issued)
    }

    async fn commit_stop(&self, s: StopCommit) -> Result<(), PortError> {
        let mut st = self.state.lock().unwrap();
        let mut snap = st.stored.clone().unwrap_or_else(empty);
        let doc = snap
            .sessions
            .get_mut(&s.session_id)
            .ok_or_else(|| PortError::Rejected("unknown_document".to_string()))?;
        if doc.version != s.expected_version {
            return Err(PortError::Conflict);
        }
        doc.version += 1;
        doc.state = SessionState::Stopped;
        doc.stopped_at = Some(s.stopped_at.as_str().to_string());
        snap.revisions += 1;
        st.stored = Some(snap);
        Ok(())
    }
}
