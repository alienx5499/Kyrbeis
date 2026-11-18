//! `RoutedBackend` (design D1): writes and passes go to the real side; read
//! methods for `sandbox-` ids go to the sandbox side, so a sandbox id never
//! reaches the real stores, mirror or anchors (S3.2, S3.3, S5).
use crate::backend::{
    AnchorPass, Backend, BoxFut, LedgerReads, LedgerWrites, LoopPasses, SandboxFut, SandboxOps,
    Verify, VerifyFut,
};
use crate::requests::BlockRequest;
use crate::sandbox_part::SandboxPart;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_ledger::domain::journal::{BlockHeight, Digest, DigestId, LedgerId, RevisionRecord};
use kyrbeis_ledger::{ConsistencyProof, Hash, InclusionProof};
use kyrbeis_sandbox::domain::notice::ID_PREFIX;
use kyrbeis_verification::domain::Report;
use std::sync::Arc;

pub struct RoutedBackend {
    real: Arc<dyn Backend>,
    sandbox: Arc<dyn SandboxPart>,
}

impl RoutedBackend {
    pub fn new(real: Arc<dyn Backend>, sandbox: Arc<dyn SandboxPart>) -> Self {
        Self { real, sandbox }
    }
}

/// Real ids are UUIDs, so the prefix cannot collide with one.
fn is_sandbox(ledger: &LedgerId) -> bool {
    ledger.as_str().starts_with(ID_PREFIX)
}

impl LedgerWrites for RoutedBackend {
    fn create_ledger<'a>(&'a self, name: String) -> BoxFut<'a, LedgerId> {
        self.real.create_ledger(name)
    }
    fn create_table<'a>(&'a self, ledger: &'a LedgerId, name: String) -> BoxFut<'a, ()> {
        self.real.create_table(ledger, name)
    }
    fn commit_block<'a>(
        &'a self,
        ledger: &'a LedgerId,
        request: BlockRequest,
    ) -> BoxFut<'a, BlockHeight> {
        self.real.commit_block(ledger, request)
    }
    fn issue_digest<'a>(&'a self, ledger: &'a LedgerId) -> BoxFut<'a, DigestId> {
        self.real.issue_digest(ledger)
    }
}
impl LedgerReads for RoutedBackend {
    fn get_document<'a>(
        &'a self,
        ledger: &'a LedgerId,
        table: &'a str,
        document: &'a str,
    ) -> BoxFut<'a, Option<RevisionRecord>> {
        match is_sandbox(ledger) {
            true => self.sandbox.get_document(ledger, table, document),
            false => self.real.get_document(ledger, table, document),
        }
    }
    fn get_history<'a>(
        &'a self,
        ledger: &'a LedgerId,
        table: &'a str,
        document: &'a str,
    ) -> BoxFut<'a, Vec<RevisionRecord>> {
        match is_sandbox(ledger) {
            true => self.sandbox.get_history(ledger, table, document),
            false => self.real.get_history(ledger, table, document),
        }
    }
    fn list_digests<'a>(&'a self, ledger: &'a LedgerId) -> BoxFut<'a, Vec<(DigestId, Digest)>> {
        match is_sandbox(ledger) {
            true => self.sandbox.list_digests(ledger),
            false => self.real.list_digests(ledger),
        }
    }
    fn get_head<'a>(
        &'a self,
        ledger: &'a LedgerId,
        table: &'a str,
        document: &'a str,
        digest: &'a DigestId,
    ) -> BoxFut<'a, Option<RevisionRecord>> {
        match is_sandbox(ledger) {
            true => self.sandbox.get_head(ledger, table, document, digest),
            false => self.real.get_head(ledger, table, document, digest),
        }
    }
    fn prove_inclusion<'a>(
        &'a self,
        ledger: &'a LedgerId,
        seq: u64,
        digest: &'a DigestId,
    ) -> BoxFut<'a, (InclusionProof, Hash)> {
        match is_sandbox(ledger) {
            true => self.sandbox.prove_inclusion(ledger, seq, digest),
            false => self.real.prove_inclusion(ledger, seq, digest),
        }
    }
    fn prove_consistency<'a>(
        &'a self,
        ledger: &'a LedgerId,
        old: &'a DigestId,
        new: &'a DigestId,
    ) -> BoxFut<'a, ConsistencyProof> {
        match is_sandbox(ledger) {
            true => self.sandbox.prove_consistency(ledger, old, new),
            false => self.real.prove_consistency(ledger, old, new),
        }
    }
}
impl Verify for RoutedBackend {
    /// A sandbox ledger is never anchored, so there is nothing to look up.
    fn get_anchor<'a>(
        &'a self,
        ledger: &'a LedgerId,
        digest: &'a DigestId,
    ) -> BoxFut<'a, Option<Anchor>> {
        match is_sandbox(ledger) {
            true => Box::pin(async { Ok(None) }),
            false => self.real.get_anchor(ledger, digest),
        }
    }
    fn verify<'a>(&'a self, ledger: &'a LedgerId) -> VerifyFut<'a, Report> {
        match is_sandbox(ledger) {
            true => self.sandbox.verify(ledger),
            false => self.real.verify(ledger),
        }
    }
}
impl LoopPasses for RoutedBackend {
    fn ledger_ids<'a>(&'a self) -> BoxFut<'a, Vec<LedgerId>> {
        self.real.ledger_ids()
    }
    fn digest_pass<'a>(&'a self) -> BoxFut<'a, Vec<DigestId>> {
        self.real.digest_pass()
    }
    fn anchor_pass<'a>(&'a self) -> BoxFut<'a, AnchorPass> {
        self.real.anchor_pass()
    }
}
impl SandboxOps for RoutedBackend {
    fn sandbox_enabled(&self) -> bool {
        true
    }
    fn create_sandbox<'a>(&'a self) -> SandboxFut<'a, LedgerId> {
        self.sandbox.create()
    }
    fn purge_sandboxes<'a>(&'a self) -> SandboxFut<'a, ()> {
        self.sandbox.purge()
    }
}
