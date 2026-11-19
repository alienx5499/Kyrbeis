//! A recording wrapper around the in-memory fake Port. Every call is delegated to the
//! real fake, which enforces the ledger contract; the wrapper only notes what was sent.
use std::sync::Mutex;

use invoices::app::fake::{Calls, FakePort};
use invoices::app::port::{
    AnchorView, DigestOutcome, DigestView, InclusionView, Port, PortError, RevisionView, Stored,
    Write,
};

#[derive(Default)]
pub struct Spy {
    pub inner: FakePort,
    pub blocks: Mutex<Vec<Vec<Write>>>,
    pub ledger_names: Mutex<Vec<String>>,
    pub ledger_ids: Mutex<Vec<String>>,
    /// `(ledger, table)` of every `create_table` call.
    pub tables: Mutex<Vec<(String, String)>>,
    /// When set, a digest loop digests the journal right after every commit.
    pub digest_loop: std::sync::atomic::AtomicBool,
}

impl Spy {
    pub fn calls(&self) -> Calls {
        self.inner.calls()
    }
    pub fn blocks(&self) -> Vec<Vec<Write>> {
        self.blocks.lock().expect("lock").clone()
    }
}

impl Port for Spy {
    async fn create_ledger(&self, name: &str) -> Result<String, PortError> {
        self.ledger_names
            .lock()
            .expect("lock")
            .push(name.to_owned());
        let id = self.inner.create_ledger(name).await?;
        self.ledger_ids.lock().expect("lock").push(id.clone());
        Ok(id)
    }
    async fn create_table(&self, ledger: &str, name: &str) -> Result<(), PortError> {
        self.tables
            .lock()
            .expect("lock")
            .push((ledger.to_owned(), name.to_owned()));
        self.inner.create_table(ledger, name).await
    }
    async fn read(&self, table: &str, id: &str) -> Result<Option<Stored>, PortError> {
        self.inner.read(table, id).await
    }
    async fn commit(&self, writes: Vec<Write>) -> Result<(), PortError> {
        self.blocks.lock().expect("lock").push(writes.clone());
        self.inner.commit(writes).await?;
        if self.digest_loop.load(std::sync::atomic::Ordering::SeqCst) {
            self.inner.issue_digest().await?;
        }
        Ok(())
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
