//! The sandbox side of a routed backend (design D1): the commands and the
//! read queries that serve `sandbox-` ids from the sandbox schema. Boxed
//! futures keep it object safe. No adapter type is named here.
use crate::backend::{BoxFut, SandboxFut, VerifyFut};
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionRecord};
use kyrbeis_ledger::{ConsistencyProof, Hash, InclusionProof};
use kyrbeis_verification::domain::Report;

pub trait SandboxPart: Send + Sync {
    /// Command: build a sandbox ledger and return its id.
    fn create<'a>(&'a self) -> SandboxFut<'a, LedgerId>;
    /// Command: delete expired sandbox ledgers.
    fn purge<'a>(&'a self) -> SandboxFut<'a, ()>;
    fn get_document<'a>(
        &'a self,
        ledger: &'a LedgerId,
        table: &'a str,
        document: &'a str,
    ) -> BoxFut<'a, Option<RevisionRecord>>;
    fn get_history<'a>(
        &'a self,
        ledger: &'a LedgerId,
        table: &'a str,
        document: &'a str,
    ) -> BoxFut<'a, Vec<RevisionRecord>>;
    fn list_digests<'a>(&'a self, ledger: &'a LedgerId) -> BoxFut<'a, Vec<(DigestId, Digest)>>;
    fn prove_inclusion<'a>(
        &'a self,
        ledger: &'a LedgerId,
        seq: u64,
        digest: &'a DigestId,
    ) -> BoxFut<'a, (InclusionProof, Hash)>;
    fn prove_consistency<'a>(
        &'a self,
        ledger: &'a LedgerId,
        old: &'a DigestId,
        new: &'a DigestId,
    ) -> BoxFut<'a, ConsistencyProof>;
    fn verify<'a>(&'a self, ledger: &'a LedgerId) -> VerifyFut<'a, Report>;
}
