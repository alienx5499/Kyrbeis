// LedgerTip: the aggregate that numbers revisions and keeps the Merkle frontier.
use super::error::JournalError;
use super::ids::{DocumentId, LedgerId, TableName, Version};
use super::record::JournalEvent;
use crate::domain::merkle::{Frontier, Hash};
use std::collections::{BTreeMap, BTreeSet};

/// Current state of one document: its newest version and whether it is deleted.
pub(super) type DocState = (Version, bool);

/// The newest point of one ledger, with everything needed to commit the next block.
#[derive(Debug, PartialEq, Eq)]
pub struct LedgerTip {
    pub(super) id: LedgerId,
    pub(super) next_seq: u64,
    pub(super) next_height: u64,
    pub(super) frontier: Frontier,
    pub(super) tables: BTreeSet<TableName>,
    pub(super) current: BTreeMap<(TableName, DocumentId), DocState>,
}

impl LedgerTip {
    /// An empty ledger with no tables.
    pub fn new(id: LedgerId) -> Self {
        LedgerTip {
            id,
            next_seq: 0,
            next_height: 0,
            frontier: Frontier::empty(),
            tables: BTreeSet::new(),
            current: BTreeMap::new(),
        }
    }

    /// Rebuilds a tip from stored data: the frontier from the leaf hashes in seq
    /// order, and `current` from each document's state. A document given twice
    /// keeps its last state, so replaying every record in seq order also works.
    pub fn restore(
        id: LedgerId,
        tables: BTreeSet<TableName>,
        leaf_hashes: impl IntoIterator<Item = Hash>,
        latest: impl IntoIterator<Item = ((TableName, DocumentId), (Version, bool))>,
        next_height: u64,
    ) -> Self {
        let frontier = Frontier::from_leaves(leaf_hashes);
        let mut current = BTreeMap::new();
        current.extend(latest);
        LedgerTip {
            id,
            next_seq: frontier.size(),
            next_height,
            frontier,
            tables,
            current,
        }
    }

    /// Adds a table, or returns `TableExists` and changes nothing.
    pub fn create_table(&mut self, name: TableName) -> Result<JournalEvent, JournalError> {
        if self.tables.contains(&name) {
            return Err(JournalError::TableExists);
        }
        self.tables.insert(name.clone());
        Ok(JournalEvent::TableCreated { table: name })
    }

    pub fn id(&self) -> &LedgerId {
        &self.id
    }
    pub fn next_seq(&self) -> u64 {
        self.next_seq
    }
    pub fn next_height(&self) -> u64 {
        self.next_height
    }
    pub fn frontier(&self) -> &Frontier {
        &self.frontier
    }
    pub fn tables(&self) -> &BTreeSet<TableName> {
        &self.tables
    }
    pub fn current(&self) -> &BTreeMap<(TableName, DocumentId), (Version, bool)> {
        &self.current
    }
}
