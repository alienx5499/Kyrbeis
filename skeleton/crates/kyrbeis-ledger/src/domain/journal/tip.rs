// LedgerTip: the aggregate that numbers revisions and keeps the Merkle tree.
// Not Clone, because MerkleTree is not Clone.
use super::error::JournalError;
use super::ids::{DocumentId, LedgerId, TableName, Version};
use super::record::{JournalEvent, RevisionRecord};
use crate::domain::merkle::MerkleTree;
use std::collections::{BTreeMap, BTreeSet};

/// Current state of one document: its newest version and whether it is deleted.
pub(super) type DocState = (Version, bool);

/// The newest point of one ledger, with everything needed to commit the next block.
#[derive(Debug, PartialEq, Eq)]
pub struct LedgerTip {
    pub(super) id: LedgerId,
    pub(super) next_seq: u64,
    pub(super) next_height: u64,
    pub(super) tree: MerkleTree,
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
            tree: MerkleTree::new(),
            tables: BTreeSet::new(),
            current: BTreeMap::new(),
        }
    }

    /// Rebuilds a tip from stored data: the tree from the leaf hashes in seq
    /// order, and `current` from the last record of each document.
    pub fn restore(
        id: LedgerId,
        tables: BTreeSet<TableName>,
        revisions: &[RevisionRecord],
        next_height: u64,
    ) -> Self {
        let mut tree = MerkleTree::new();
        let mut current = BTreeMap::new();
        for r in revisions {
            tree.push(r.leaf_hash);
            current.insert(
                (r.table.clone(), r.document_id.clone()),
                (r.version, r.deleted),
            );
        }
        LedgerTip {
            id,
            next_seq: tree.size(),
            next_height,
            tree,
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
    pub fn tree(&self) -> &MerkleTree {
        &self.tree
    }
    pub fn tables(&self) -> &BTreeSet<TableName> {
        &self.tables
    }
    pub fn current(&self) -> &BTreeMap<(TableName, DocumentId), (Version, bool)> {
        &self.current
    }
}
