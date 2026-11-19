//! A Port wrapper that makes one numbered commit fail with `Unreachable` before it
//! reaches the ledger. Every other call goes to the real fake behind the Spy.
use std::sync::atomic::{AtomicUsize, Ordering};

use invoices::app::port::{
    AnchorView, DigestOutcome, DigestView, InclusionView, Port, PortError, RevisionView, Stored,
    Write,
};

use super::spy::Spy;

pub struct FlakyCommit<'a> {
    inner: &'a Spy,
    fail_on: usize,
    seen: AtomicUsize,
}

impl<'a> FlakyCommit<'a> {
    /// `fail_on` counts commits from 1.
    pub fn new(inner: &'a Spy, fail_on: usize) -> Self {
        Self {
            inner,
            fail_on,
            seen: AtomicUsize::new(0),
        }
    }
}

impl Port for FlakyCommit<'_> {
    async fn create_ledger(&self, name: &str) -> Result<String, PortError> {
        self.inner.create_ledger(name).await
    }
    async fn create_table(&self, ledger: &str, name: &str) -> Result<(), PortError> {
        self.inner.create_table(ledger, name).await
    }
    async fn read(&self, table: &str, id: &str) -> Result<Option<Stored>, PortError> {
        self.inner.read(table, id).await
    }
    async fn commit(&self, writes: Vec<Write>) -> Result<(), PortError> {
        if self.seen.fetch_add(1, Ordering::SeqCst) + 1 == self.fail_on {
            return Err(PortError::Unreachable);
        }
        self.inner.commit(writes).await
    }
    async fn history(&self, table: &str, id: &str) -> Result<Vec<RevisionView>, PortError> {
        self.inner.history(table, id).await
    }
    async fn digests(&self) -> Result<Vec<DigestView>, PortError> {
        self.inner.digests().await
    }
    async fn issue_digest(&self) -> Result<DigestOutcome, PortError> {
        self.inner.issue_digest().await
    }
    async fn inclusion(&self, seq: u64, digest_id: &str) -> Result<InclusionView, PortError> {
        self.inner.inclusion(seq, digest_id).await
    }
    async fn anchor(&self, digest_id: &str) -> Result<Option<AnchorView>, PortError> {
        self.inner.anchor(digest_id).await
    }
}
