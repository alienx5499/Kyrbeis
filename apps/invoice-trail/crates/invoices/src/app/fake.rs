//! In-memory Port for tests. It follows the real contract: create-only when
//! `expected_version` is omitted, version check otherwise, blocks all or nothing,
//! versions from 0. History returns the full preimage (F4); leaves, digest roots and inclusion
//! paths come from a real RFC 6962 tree (`fake_merkle`).
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

use serde_json::json;

use super::fake_merkle::{audit_path, leaf_of, root};
use super::port::{
    AnchorView, DigestOutcome, DigestView, InclusionView, Port, PortError, RevisionView, Stored,
    Write,
};

/// How many times each Port method was called.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Calls {
    pub create_ledger: usize,
    pub create_table: usize,
    pub read: usize,
    pub commit: usize,
    pub history: usize,
    pub digests: usize,
    pub issue_digest: usize,
    pub inclusion: usize,
    pub anchor: usize,
}

impl Calls {
    /// Every call of every method.
    pub fn total(&self) -> usize {
        self.create_ledger
            + self.create_table
            + self.read
            + self.commit
            + self.history
            + self.digests
            + self.issue_digest
            + self.inclusion
            + self.anchor
    }

    /// Calls that can change the ledger.
    pub fn writes(&self) -> usize {
        self.create_ledger + self.create_table + self.commit + self.issue_digest
    }
}

#[derive(Debug, Clone, Default)]
struct State {
    ledgers: usize,
    ledger_name: Option<String>,
    blocks: u64,
    tables: BTreeMap<String, BTreeMap<String, Vec<RevisionView>>>,
    journal: Vec<String>,
    digests: Vec<DigestView>,
    anchors: BTreeMap<String, AnchorView>,
    calls: Calls,
}

/// The fake ledger.
#[derive(Debug, Default)]
pub struct FakePort {
    state: Mutex<State>,
}

impl FakePort {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("fake port lock")
    }

    /// Call counts so far.
    pub fn calls(&self) -> Calls {
        self.lock().calls
    }

    /// Number of revisions in the journal.
    pub fn journal_len(&self) -> usize {
        self.lock().journal.len()
    }

    /// Test helper: set the anchor a digest reports.
    pub fn set_anchor(&self, digest_id: &str, anchor: AnchorView) {
        self.lock().anchors.insert(digest_id.to_string(), anchor);
    }
}

fn apply(state: &mut State, w: Write) -> Result<(), PortError> {
    let docs = state
        .tables
        .get_mut(&w.table)
        .ok_or_else(|| PortError::Rejected("unknown_table".into()))?;
    let revs = docs.entry(w.document_id.clone()).or_default();
    let next = match (w.expected_version, revs.last()) {
        (None, None) => 0,
        (Some(v), Some(last)) if last.version == v => v + 1,
        _ => return Err(PortError::Conflict),
    };
    let seq = state.journal.len() as u64;
    // The full preimage (design F4), with a fixed clock so tests are deterministic.
    let canonical = json!({
        "v": 1,
        "ledger": state.ledger_name.clone().unwrap_or_else(|| "fake-ledger".to_owned()),
        "seq": seq,
        "block_height": state.blocks,
        "table": w.table,
        "document_id": w.document_id,
        "version": next,
        "op": "put",
        "meta": {
            "actor": w.actor,
            "reason": w.reason,
            "at": format!("2026-11-01T00:{:02}:{:02}Z", (seq / 60) % 60, seq % 60),
        },
        "data": w.data,
    });
    let leaf = leaf_of(&canonical);
    state.journal.push(leaf.clone());
    revs.push(RevisionView {
        version: next,
        seq,
        leaf_hash: leaf,
        canonical,
    });
    Ok(())
}

impl Port for FakePort {
    async fn create_ledger(&self, name: &str) -> Result<String, PortError> {
        let mut s = self.lock();
        s.calls.create_ledger += 1;
        if name.is_empty() {
            return Err(PortError::Rejected("invalid_name".into()));
        }
        s.ledgers += 1;
        s.ledger_name = Some(name.to_string());
        Ok(format!("00000000-0000-4000-8000-{:012x}", s.ledgers))
    }

    /// One ledger per fake: `ledger` is not checked.
    async fn create_table(&self, _ledger: &str, name: &str) -> Result<(), PortError> {
        let mut s = self.lock();
        s.calls.create_table += 1;
        s.tables.entry(name.to_string()).or_default();
        Ok(())
    }

    async fn read(&self, table: &str, id: &str) -> Result<Option<Stored>, PortError> {
        let mut s = self.lock();
        s.calls.read += 1;
        let docs = s
            .tables
            .get(table)
            .ok_or_else(|| PortError::Rejected("unknown_table".into()))?;
        Ok(docs.get(id).and_then(|r| r.last()).map(|r| Stored {
            version: r.version,
            seq: r.seq,
            data: r.canonical["data"].clone(),
        }))
    }

    async fn commit(&self, writes: Vec<Write>) -> Result<(), PortError> {
        let mut s = self.lock();
        s.calls.commit += 1;
        let mut staged = s.clone();
        for w in writes {
            apply(&mut staged, w)?;
        }
        staged.blocks += 1;
        staged.calls = s.calls;
        *s = staged;
        Ok(())
    }

    async fn history(&self, table: &str, id: &str) -> Result<Vec<RevisionView>, PortError> {
        let mut s = self.lock();
        s.calls.history += 1;
        let docs = s
            .tables
            .get(table)
            .ok_or_else(|| PortError::Rejected("unknown_table".into()))?;
        docs.get(id)
            .cloned()
            .ok_or_else(|| PortError::Rejected("unknown_document".into()))
    }

    async fn digests(&self) -> Result<Vec<DigestView>, PortError> {
        let mut s = self.lock();
        s.calls.digests += 1;
        Ok(s.digests.clone())
    }

    async fn issue_digest(&self) -> Result<DigestOutcome, PortError> {
        let mut s = self.lock();
        s.calls.issue_digest += 1;
        if s.journal.is_empty() {
            return Err(PortError::Rejected("empty_ledger".into()));
        }
        let size = s.journal.len() as u64;
        // Like the real API: one digest per tree size.
        if s.digests.last().is_some_and(|d| d.tree_size == size) {
            return Ok(DigestOutcome::AlreadyCovered);
        }
        let root = root(&s.journal);
        let id = format!("00000000-0000-4000-8000-{:012x}", s.digests.len() + 1);
        s.digests.push(DigestView {
            id,
            tip_seq: size - 1,
            tree_size: size,
            root,
        });
        Ok(DigestOutcome::Issued)
    }

    async fn inclusion(&self, seq: u64, digest_id: &str) -> Result<InclusionView, PortError> {
        let mut s = self.lock();
        s.calls.inclusion += 1;
        let d = s
            .digests
            .iter()
            .find(|d| d.id == digest_id)
            .ok_or_else(|| PortError::Rejected("unknown_digest".into()))?;
        if seq > d.tip_seq {
            return Err(PortError::Rejected("seq_beyond_digest".into()));
        }
        let leaves = &s.journal[..d.tree_size as usize];
        Ok(InclusionView {
            seq,
            leaf_hash: leaves[seq as usize].clone(),
            tree_size: d.tree_size,
            root: d.root.clone(),
            path: audit_path(seq as usize, leaves),
        })
    }

    async fn anchor(&self, digest_id: &str) -> Result<Option<AnchorView>, PortError> {
        let mut s = self.lock();
        s.calls.anchor += 1;
        Ok(s.anchors.get(digest_id).cloned())
    }
}
