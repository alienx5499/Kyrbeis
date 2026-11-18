//! A backend whose loop passes fail or panic on demand; everything else is
//! served by an inner `MemoryWiring`.
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_api::backend::{
    AnchorPass, BoxFut, LedgerReads, LedgerWrites, LoopPasses, SandboxFut, SandboxOps, Verify,
    VerifyFut,
};
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::requests::BlockRequest;
use kyrbeis_ledger::domain::journal::{BlockHeight, Digest, DigestId, LedgerId, RevisionRecord};
use kyrbeis_ledger::{AppError, ConsistencyProof, Hash, InclusionProof};
use kyrbeis_sandbox::domain::error::SandboxError;
use kyrbeis_verification::domain::Report;
use std::sync::atomic::{AtomicU8, Ordering};

pub const FAIL: u8 = 0;
pub const PANIC: u8 = 1;
pub const WORK: u8 = 2;

pub struct Flaky {
    pub inner: MemoryWiring,
    pub mode: AtomicU8,
}

impl Flaky {
    pub fn new() -> Self {
        Self {
            inner: MemoryWiring::new(),
            mode: AtomicU8::new(FAIL),
        }
    }
    pub fn set(&self, mode: u8) {
        self.mode.store(mode, Ordering::SeqCst);
    }
    fn mode(&self) -> u8 {
        self.mode.load(Ordering::SeqCst)
    }
}

impl LoopPasses for Flaky {
    fn digest_pass<'a>(&'a self) -> BoxFut<'a, Vec<DigestId>> {
        Box::pin(async move {
            match self.mode() {
                FAIL => Err(AppError::Store("SELECT secret FROM pg".into())),
                PANIC => panic!("injected panic"),
                _ => self.inner.digest_pass().await,
            }
        })
    }
    fn anchor_pass<'a>(&'a self) -> BoxFut<'a, AnchorPass> {
        Box::pin(async move {
            match self.mode() {
                FAIL => Err(AppError::Store("connection refused".into())),
                PANIC => panic!("injected panic"),
                _ => self.inner.anchor_pass().await,
            }
        })
    }
    fn ledger_ids<'a>(&'a self) -> BoxFut<'a, Vec<LedgerId>> {
        self.inner.ledger_ids()
    }
}
impl LedgerWrites for Flaky {
    fn create_ledger<'a>(&'a self, name: String) -> BoxFut<'a, LedgerId> {
        self.inner.create_ledger(name)
    }
    fn create_table<'a>(&'a self, l: &'a LedgerId, name: String) -> BoxFut<'a, ()> {
        self.inner.create_table(l, name)
    }
    fn commit_block<'a>(&'a self, l: &'a LedgerId, r: BlockRequest) -> BoxFut<'a, BlockHeight> {
        self.inner.commit_block(l, r)
    }
    fn issue_digest<'a>(&'a self, l: &'a LedgerId) -> BoxFut<'a, DigestId> {
        self.inner.issue_digest(l)
    }
}
impl LedgerReads for Flaky {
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
        seq: u64,
        d: &'a DigestId,
    ) -> BoxFut<'a, (InclusionProof, Hash)> {
        self.inner.prove_inclusion(l, seq, d)
    }
    fn prove_consistency<'a>(
        &'a self,
        l: &'a LedgerId,
        old: &'a DigestId,
        new: &'a DigestId,
    ) -> BoxFut<'a, ConsistencyProof> {
        self.inner.prove_consistency(l, old, new)
    }
}
impl Verify for Flaky {
    fn get_anchor<'a>(&'a self, l: &'a LedgerId, d: &'a DigestId) -> BoxFut<'a, Option<Anchor>> {
        self.inner.get_anchor(l, d)
    }
    fn verify<'a>(&'a self, l: &'a LedgerId) -> VerifyFut<'a, Report> {
        self.inner.verify(l)
    }
}
impl SandboxOps for Flaky {
    fn purge_sandboxes<'a>(&'a self) -> SandboxFut<'a, ()> {
        Box::pin(async move {
            match self.mode() {
                FAIL => Err(SandboxError::Store),
                PANIC => panic!("injected panic"),
                _ => Ok(()),
            }
        })
    }
}
