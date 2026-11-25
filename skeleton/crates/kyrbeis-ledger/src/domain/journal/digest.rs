// issue_digest: a read-only fingerprint of the whole journal (JRN-8).
use super::error::JournalError;
use super::ids::RevisionSeq;
use super::record::Digest;
use super::tip::LedgerTip;
use crate::domain::merkle::MerkleError;

impl LedgerTip {
    /// Digest of every revision so far, or `EmptyLedger`. Never changes the tip.
    pub fn issue_digest(&self, at: &str) -> Result<Digest, JournalError> {
        let tree_size = self.next_seq;
        if tree_size == 0 {
            return Err(JournalError::EmptyLedger);
        }
        if self.frontier.size() != tree_size {
            return Err(JournalError::Merkle(MerkleError::SizeOutOfRange));
        }
        let root = self.frontier.root();
        Ok(Digest {
            tip_seq: RevisionSeq(tree_size.saturating_sub(1)),
            tree_size,
            root,
            issued_at: at.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::journal::ids::LedgerId;

    // proves JRN-8.3: a tip whose counter differs from its frontier reports the Merkle error.
    #[test]
    fn root_at_failure_maps_to_merkle() {
        let mut tip = LedgerTip::new(LedgerId::new("l".to_string()));
        tip.next_seq = 3;
        assert_eq!(
            tip.issue_digest("t"),
            Err(JournalError::Merkle(MerkleError::SizeOutOfRange))
        );
    }
}
