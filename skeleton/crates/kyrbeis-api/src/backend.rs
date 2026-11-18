//! Object-safe ports at the HTTP edge (design D1). Commands return only an id
//! or nothing; queries return domain values that `json/` maps. `Backend` is
//! the sum of five narrow traits; a handler takes the one it uses (S2).
use crate::requests::BlockRequest;
use kyrbeis_anchoring::app::report::TickReport;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_ledger::domain::journal::{BlockHeight, Digest, DigestId, LedgerId, RevisionRecord};
use kyrbeis_ledger::{AppError, ConsistencyProof, Hash, InclusionProof};
use kyrbeis_sandbox::domain::error::SandboxError;
use kyrbeis_verification::app::VerifyError;
use kyrbeis_verification::domain::Report;
use std::future::Future;
use std::pin::Pin;

/// A boxed future that is `Send`, so handlers and `tokio::spawn` can drive it.
pub type BoxFut<'a, T> = Pin<Box<dyn Future<Output = Result<T, AppError>> + Send + 'a>>;
/// Like `BoxFut`, for verification, which has its own error type.
pub type VerifyFut<'a, T> = Pin<Box<dyn Future<Output = Result<T, VerifyError>> + Send + 'a>>;

/// Like `BoxFut`, for sandbox commands, which have their own error type.
pub type SandboxFut<'a, T> = Pin<Box<dyn Future<Output = Result<T, SandboxError>> + Send + 'a>>;
/// What one anchor pass did: the worker's tick and the mirror entries written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnchorPass {
    pub tick: TickReport,
    pub published: usize,
}

/// Queries on one ledger. The real side and the sandbox side both implement
/// it through `impl_ledger_reads!`, so they answer the same input the same way.
pub trait LedgerReads: Send + Sync {
    /// `None` when the document is unknown or deleted.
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
    /// Newest revision with `seq <= tip_seq` of the digest; `None` when the
    /// document has no revision at that tip.
    fn get_head<'a>(
        &'a self,
        ledger: &'a LedgerId,
        table: &'a str,
        document: &'a str,
        digest: &'a DigestId,
    ) -> BoxFut<'a, Option<RevisionRecord>>;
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
}

/// Commands: each returns an id or nothing.
pub trait LedgerWrites: Send + Sync {
    fn create_ledger<'a>(&'a self, name: String) -> BoxFut<'a, LedgerId>;
    fn create_table<'a>(&'a self, ledger: &'a LedgerId, name: String) -> BoxFut<'a, ()>;
    fn commit_block<'a>(
        &'a self,
        ledger: &'a LedgerId,
        request: BlockRequest,
    ) -> BoxFut<'a, BlockHeight>;
    fn issue_digest<'a>(&'a self, ledger: &'a LedgerId) -> BoxFut<'a, DigestId>;
}

/// Verification and anchor lookup.
pub trait Verify: Send + Sync {
    /// `None` when no anchor exists for the digest in this ledger.
    fn get_anchor<'a>(
        &'a self,
        ledger: &'a LedgerId,
        digest: &'a DigestId,
    ) -> BoxFut<'a, Option<Anchor>>;
    /// `UnknownLedger` (through `VerifyError::Port`) when the ledger is absent.
    fn verify<'a>(&'a self, ledger: &'a LedgerId) -> VerifyFut<'a, Report>;
}

/// What the background loops call.
pub trait LoopPasses: Send + Sync {
    /// Every ledger the catalog knows.
    fn ledger_ids<'a>(&'a self) -> BoxFut<'a, Vec<LedgerId>>;
    /// Loop pass: one digest for each ledger with revisions after its newest
    /// digest (LOOP-1). Returns the ids issued.
    fn digest_pass<'a>(&'a self) -> BoxFut<'a, Vec<DigestId>>;
    /// Loop pass: `AnchorWorker::tick`, then mirror sync (LOOP-2).
    fn anchor_pass<'a>(&'a self) -> BoxFut<'a, AnchorPass>;
}

/// Sandbox switches. The defaults mean "no sandbox database".
pub trait SandboxOps: Send + Sync {
    /// Whether a sandbox database is configured (D2). Defaults to `false`.
    fn sandbox_enabled(&self) -> bool {
        false
    }
    /// Command: create a sandbox ledger and return its id. Defaults to `Disabled`.
    fn create_sandbox<'a>(&'a self) -> SandboxFut<'a, LedgerId> {
        Box::pin(async { Err(SandboxError::Disabled) })
    }
    /// Loop pass: delete expired sandbox ledgers. Defaults to a no-op.
    fn purge_sandboxes<'a>(&'a self) -> SandboxFut<'a, ()> {
        Box::pin(async { Ok(()) })
    }
}

/// Everything the HTTP edge and the loops need. Implemented for any type that
/// has the five narrow traits.
pub trait Backend: LedgerReads + LedgerWrites + Verify + LoopPasses + SandboxOps {}

impl<T: LedgerReads + LedgerWrites + Verify + LoopPasses + SandboxOps> Backend for T {}
