//! A Port wrapper that lets a concurrent writer win the race: just before the next
//! commit it bumps one document's version through the real fake, then forwards the
//! original block. The fake then enforces `expected_version` for real.
use std::sync::atomic::{AtomicBool, Ordering};

use invoices::app::port::{
    AnchorView, DigestOutcome, DigestView, InclusionView, Port, PortError, RevisionView, Stored,
    Write,
};

use super::spy::Spy;

pub struct Racing {
    pub inner: Spy,
    table: String,
    id: String,
    armed: AtomicBool,
}

impl Racing {
    pub fn new(inner: Spy, table: &str, id: &str) -> Self {
        Self {
            inner,
            table: table.to_owned(),
            id: id.to_owned(),
            armed: AtomicBool::new(false),
        }
    }

    /// The next commit is preceded by one foreign write to the watched document.
    pub fn arm(&self) {
        self.armed.store(true, Ordering::SeqCst);
    }
}

impl Port for Racing {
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
        if self.armed.swap(false, Ordering::SeqCst) {
            let stored = self
                .inner
                .read(&self.table, &self.id)
                .await?
                .expect("watched document exists");
            let rival = Write {
                table: self.table.clone(),
                document_id: self.id.clone(),
                data: stored.data,
                actor: "rival".to_owned(),
                reason: "concurrent".to_owned(),
                expected_version: Some(stored.version),
            };
            self.inner.commit(vec![rival]).await?;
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
