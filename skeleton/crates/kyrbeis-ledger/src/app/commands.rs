// Command handlers: load the tip, run the pure domain step, then make one port write.
use super::error::AppError;
use super::ports::{Clock, DigestStore, IdGenerator, JournalStore};
use crate::domain::journal::{
    BlockHeight, DigestId, DocumentWrite, JournalEvent, LedgerId, TableName,
};

/// `name` is the caller's own label. It is accepted and not stored (JRN-14.1
/// asks only for an empty ledger and its id): ledgers are addressed by id, and
/// no query returns a name.
pub struct CreateLedger {
    pub name: String,
}

pub struct CreateTable {
    pub ledger: LedgerId,
    pub name: String,
}

pub struct CommitBlock {
    pub ledger: LedgerId,
    pub writes: Vec<DocumentWrite>,
}

pub struct IssueDigest {
    pub ledger: LedgerId,
}

/// Creates an empty ledger and returns its id. The id comes from the generator;
/// the name is not stored (see `CreateLedger`).
pub async fn create_ledger<S: JournalStore, I: IdGenerator>(
    store: &S,
    ids: &I,
    _command: CreateLedger,
) -> Result<LedgerId, AppError> {
    let id = ids.ledger_id();
    store.create_ledger(&id).await?;
    Ok(id)
}

pub async fn create_table<S: JournalStore>(
    store: &S,
    command: CreateTable,
) -> Result<(), AppError> {
    let name = TableName::new(&command.name)?;
    let mut tip = store.load_tip(&command.ledger).await?;
    let event = tip.create_table(name.clone())?;
    store.create_table(&command.ledger, &name, &[event]).await
}

pub async fn commit_block<S: JournalStore>(
    store: &S,
    command: CommitBlock,
) -> Result<BlockHeight, AppError> {
    let mut tip = store.load_tip(&command.ledger).await?;
    let block = tip.commit_block(&command.writes)?;
    store
        .append_block(&command.ledger, &block, &block.events)
        .await?;
    Ok(block.height)
}

pub async fn issue_digest<S: JournalStore, D: DigestStore, K: Clock, I: IdGenerator>(
    store: &S,
    digests: &D,
    clock: &K,
    ids: &I,
    command: IssueDigest,
) -> Result<DigestId, AppError> {
    let tip = store.load_tip(&command.ledger).await?;
    let digest = tip.issue_digest(&clock.now())?;
    let id = ids.digest_id();
    let event = JournalEvent::DigestCreated {
        digest: digest.clone(),
    };
    digests
        .save(&command.ledger, &id, &digest, &[event])
        .await?;
    Ok(id)
}

/// Issues a digest only when revisions lie after the tip of the newest digest.
/// Returns the new id, or `None` when the ledger is current.
pub async fn digest_if_behind<S: JournalStore, D: DigestStore, K: Clock, I: IdGenerator>(
    store: &S,
    digests: &D,
    clock: &K,
    ids: &I,
    ledger: &LedgerId,
) -> Result<Option<DigestId>, AppError> {
    let next_seq = store.load_tip(ledger).await?.next_seq();
    let covered = digests
        .list(ledger)
        .await?
        .iter()
        .map(|(_, d)| d.tip_seq.0 + 1)
        .max()
        .unwrap_or(0);
    if next_seq <= covered {
        return Ok(None);
    }
    let command = IssueDigest {
        ledger: ledger.clone(),
    };
    issue_digest(store, digests, clock, ids, command)
        .await
        .map(Some)
}
