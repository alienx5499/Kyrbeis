//! The sandbox side of a routed backend (design D1): the commands and the
//! read queries that serve `sandbox-` ids from the sandbox schema. Reads are
//! the shared `LedgerReads`. Boxed futures keep it object safe. No adapter
//! type is named here.
use crate::backend::{LedgerReads, SandboxFut, VerifyFut};
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_verification::domain::Report;

pub trait SandboxPart: LedgerReads {
    /// Command: build a sandbox ledger and return its id.
    fn create<'a>(&'a self) -> SandboxFut<'a, LedgerId>;
    /// Command: delete expired sandbox ledgers.
    fn purge<'a>(&'a self) -> SandboxFut<'a, ()>;
    fn verify<'a>(&'a self, ledger: &'a LedgerId) -> VerifyFut<'a, Report>;
}
