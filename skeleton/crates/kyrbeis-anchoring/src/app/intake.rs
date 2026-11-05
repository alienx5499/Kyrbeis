//! Intake step of a tick (ANC-11.1, ANC-11.2, ANC-11.4): turn polled digest
//! works into anchors and acknowledge the ones that are past `Requested`.
use super::config::WorkerConfig;
use super::ports::{AnchorOutbox, AnchorStore, DigestWork};
use super::report::TickReport;
use crate::domain::request::{RequestInput, request};
use crate::domain::state::AnchorState;
use crate::domain::time::parse_utc;
use kyrbeis_ledger::domain::journal::JournalError;
use kyrbeis_ledger::{AppError, Clock};

fn is_conflict(e: &AppError) -> bool {
    matches!(e, AppError::Journal(JournalError::VersionConflict))
}

/// Poll once and handle every work. Only a failed poll, ack or a save other
/// than a version conflict aborts; anything else goes into `report.errors`.
/// Returns the polled works, for the submit step.
pub async fn run<S: AnchorStore, O: AnchorOutbox, K: Clock>(
    store: &S,
    outbox: &O,
    clock: &K,
    config: &WorkerConfig,
    report: &mut TickReport,
) -> Result<Vec<DigestWork>, AppError> {
    let works = outbox.poll(config.poll_limit).await?;
    for work in &works {
        let existing = match store.get(&work.digest_id).await {
            Ok(found) => found,
            Err(e) => {
                report.errors.push(format!("intake get: {e}"));
                continue;
            }
        };
        match existing {
            Some(a) if !matches!(a.state, AnchorState::Requested) => {
                outbox.ack(work.outbox_id).await?;
            }
            Some(_) => {} // Requested: stays unacknowledged until submitted.
            None => create(store, clock, work, report).await?,
        }
    }
    Ok(works)
}

async fn create<S: AnchorStore, K: Clock>(
    store: &S,
    clock: &K,
    work: &DigestWork,
    report: &mut TickReport,
) -> Result<(), AppError> {
    let now = match parse_utc(&clock.now()) {
        Ok(t) => t,
        Err(e) => {
            report.errors.push(format!("intake clock: {e}"));
            return Ok(());
        }
    };
    let input = RequestInput {
        ledger: work.ledger.clone(),
        digest_id: work.digest_id.clone(),
        root: work.digest.root,
    };
    let (anchor, event) = request(input, now);
    match store.save(&anchor, None).await {
        Ok(()) => report.events.push(event),
        Err(e) if is_conflict(&e) => {
            // Someone else stored it first: reload, skip this tick (ANC-11.4).
            report.errors.push(format!("intake save: {e}"));
            if let Err(e) = store.get(&work.digest_id).await {
                report.errors.push(format!("intake reload: {e}"));
            }
        }
        Err(e) => return Err(e),
    }
    Ok(())
}
