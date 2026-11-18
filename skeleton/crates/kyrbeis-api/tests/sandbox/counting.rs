// A backend that forwards to the real one and counts the sandboxes it made,
// so a test can tell its own creations from those of parallel tests.
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_api::backend::{
    AnchorPass, Backend, BoxFut, LedgerReads, LedgerWrites, LoopPasses, SandboxFut, SandboxOps,
    Verify, VerifyFut,
};
use kyrbeis_api::requests::BlockRequest;
use kyrbeis_ledger::domain::journal::{BlockHeight, Digest, DigestId, LedgerId, RevisionRecord};
use kyrbeis_ledger::{ConsistencyProof, Hash, InclusionProof};
use kyrbeis_verification::domain::Report;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Counting {
    pub inner: Arc<dyn Backend>,
    pub created: AtomicUsize,
}

impl Counting {
    pub fn new(inner: Arc<dyn Backend>) -> Self {
        Self {
            inner,
            created: AtomicUsize::new(0),
        }
    }
    pub fn count(&self) -> usize {
        self.created.load(Ordering::SeqCst)
    }
}

impl LedgerWrites for Counting {
    fn create_ledger<'a>(&'a self, n: String) -> BoxFut<'a, LedgerId> {
        self.inner.create_ledger(n)
    }
    fn create_table<'a>(&'a self, l: &'a LedgerId, n: String) -> BoxFut<'a, ()> {
        self.inner.create_table(l, n)
    }
    fn commit_block<'a>(&'a self, l: &'a LedgerId, r: BlockRequest) -> BoxFut<'a, BlockHeight> {
        self.inner.commit_block(l, r)
    }
    fn issue_digest<'a>(&'a self, l: &'a LedgerId) -> BoxFut<'a, DigestId> {
        self.inner.issue_digest(l)
    }
}
impl LedgerReads for Counting {
    fn get_document<'a>(
        &'a self,
        l: &'a LedgerId,
        t: &'a str,
        d: &'a str,
    ) -> BoxFut<'a, Option<RevisionRecord>> {
        self.inner.get_document(l, t, d)
    }
    fn get_history<'a>(
        &'a self,
        l: &'a LedgerId,
        t: &'a str,
        d: &'a str,
    ) -> BoxFut<'a, Vec<RevisionRecord>> {
        self.inner.get_history(l, t, d)
    }
    fn list_digests<'a>(&'a self, l: &'a LedgerId) -> BoxFut<'a, Vec<(DigestId, Digest)>> {
        self.inner.list_digests(l)
    }
    fn get_head<'a>(
        &'a self,
        l: &'a LedgerId,
        t: &'a str,
        d: &'a str,
        g: &'a DigestId,
    ) -> BoxFut<'a, Option<RevisionRecord>> {
        self.inner.get_head(l, t, d, g)
    }
    fn prove_inclusion<'a>(
        &'a self,
        l: &'a LedgerId,
        s: u64,
        d: &'a DigestId,
    ) -> BoxFut<'a, (InclusionProof, Hash)> {
        self.inner.prove_inclusion(l, s, d)
    }
    fn prove_consistency<'a>(
        &'a self,
        l: &'a LedgerId,
        o: &'a DigestId,
        n: &'a DigestId,
    ) -> BoxFut<'a, ConsistencyProof> {
        self.inner.prove_consistency(l, o, n)
    }
}
impl Verify for Counting {
    fn get_anchor<'a>(&'a self, l: &'a LedgerId, d: &'a DigestId) -> BoxFut<'a, Option<Anchor>> {
        self.inner.get_anchor(l, d)
    }
    fn verify<'a>(&'a self, l: &'a LedgerId) -> VerifyFut<'a, Report> {
        self.inner.verify(l)
    }
}
impl LoopPasses for Counting {
    fn ledger_ids<'a>(&'a self) -> BoxFut<'a, Vec<LedgerId>> {
        self.inner.ledger_ids()
    }
    fn digest_pass<'a>(&'a self) -> BoxFut<'a, Vec<DigestId>> {
        self.inner.digest_pass()
    }
    fn anchor_pass<'a>(&'a self) -> BoxFut<'a, AnchorPass> {
        self.inner.anchor_pass()
    }
}
impl SandboxOps for Counting {
    fn sandbox_enabled(&self) -> bool {
        self.inner.sandbox_enabled()
    }
    fn create_sandbox<'a>(&'a self) -> SandboxFut<'a, LedgerId> {
        Box::pin(async move {
            let id = self.inner.create_sandbox().await?;
            self.created.fetch_add(1, Ordering::SeqCst);
            Ok(id)
        })
    }
    fn purge_sandboxes<'a>(&'a self) -> SandboxFut<'a, ()> {
        self.inner.purge_sandboxes()
    }
}
