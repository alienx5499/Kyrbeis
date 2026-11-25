// commit_block: check and stage in locals, touch the frontier last (JRN-4, 6, 7, 9, 10).
use super::error::JournalError;
use super::ids::{BlockHeight, RevisionSeq, Version};
use super::preimage::build_input;
use super::record::{CommittedBlock, JournalEvent, RevisionRecord};
use super::tip::LedgerTip;
use super::write::{DocumentWrite, WriteOp};
use kyrbeis_hash::{canonical_preimage, leaf_hash};
use std::collections::BTreeSet;

impl LedgerTip {
    /// Commits all writes as one block, or returns the first error and changes nothing.
    pub fn commit_block(
        &mut self,
        writes: &[DocumentWrite],
    ) -> Result<CommittedBlock, JournalError> {
        if writes.is_empty() {
            return Err(JournalError::EmptyBlock);
        }
        let mut seen = BTreeSet::new();
        for w in writes {
            if !seen.insert((&w.table, &w.document_id)) {
                return Err(JournalError::DuplicateDocumentInBlock);
            }
        }
        let height = self.next_height;
        let mut seq = self.next_seq;
        let mut stage = Vec::with_capacity(writes.len());
        for w in writes {
            let record = self.stage_write(seq, height, w)?;
            stage.push(record);
            seq = seq.saturating_add(1);
        }
        let first_seq = RevisionSeq(self.next_seq);
        let last_seq = RevisionSeq(seq.saturating_sub(1));
        let mut events = vec![JournalEvent::BlockCommitted {
            height: BlockHeight(height),
            first_seq,
            last_seq,
        }];
        events.extend(stage.iter().map(|r| JournalEvent::RevisionAppended {
            seq: r.seq,
            table: r.table.clone(),
            document_id: r.document_id.clone(),
            version: r.version,
            leaf_hash: r.leaf_hash,
        }));
        let mut frontier = self.frontier.clone();
        for r in &stage {
            frontier.push(r.leaf_hash).map_err(JournalError::Merkle)?;
        }
        // Nothing below can fail: the tip changes only now.
        self.frontier = frontier;
        for r in &stage {
            self.current.insert(
                (r.table.clone(), r.document_id.clone()),
                (r.version, r.deleted),
            );
        }
        self.next_seq = seq;
        self.next_height = height.saturating_add(1);
        Ok(CommittedBlock {
            height: BlockHeight(height),
            first_seq,
            last_seq,
            revisions: stage,
            events,
        })
    }

    /// Runs the per-write checks of JRN-10.5 and hashes the revision. Reads `self` only.
    fn stage_write(
        &self,
        seq: u64,
        height: u64,
        w: &DocumentWrite,
    ) -> Result<RevisionRecord, JournalError> {
        if !self.tables.contains(&w.table) {
            return Err(JournalError::UnknownTable);
        }
        let state = self.current.get(&(w.table.clone(), w.document_id.clone()));
        let is_delete = matches!(w.op, WriteOp::Delete);
        if matches!(state, Some((_, true))) {
            return Err(JournalError::WriteAfterDelete);
        }
        if is_delete && state.is_none() {
            return Err(JournalError::DeleteMissing);
        }
        let version = match (state, w.expected_version) {
            (None, None) => Version(0),
            (Some((v, false)), Some(e)) if *v == e => Version(v.0.saturating_add(1)),
            _ => return Err(JournalError::VersionConflict),
        };
        let input = build_input(&self.id, seq, height, version.0, w);
        let canonical_bytes = canonical_preimage(&input).map_err(JournalError::Hash)?;
        Ok(RevisionRecord {
            seq: RevisionSeq(seq),
            table: w.table.clone(),
            document_id: w.document_id.clone(),
            version,
            leaf_hash: leaf_hash(&canonical_bytes),
            canonical_bytes,
            deleted: is_delete,
        })
    }
}
