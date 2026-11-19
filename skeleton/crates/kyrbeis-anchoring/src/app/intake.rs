//! Intake step of a tick (ANC-11.1, ANC-11.2, ANC-11.4): turn polled digest
//! works into anchors and acknowledge the ones that are past `Requested`.
use super::config::WorkerConfig;
use super::error::AnchoringError;
use super::fault::UpgradeFault;
use super::ports::{AnchorOutbox, AnchorStore, DigestWork};
use super::report::TickReport;
use super::retry::{now_or_report, save_or_skip};
use crate::domain::request::{RequestInput, request};
use crate::domain::state::AnchorState;
use kyrbeis_ledger::Clock;

/// Poll once and handle every work. Only a failed poll, ack or a save other
/// than a version conflict aborts; anything else goes into `report.errors`.
/// Returns the polled works, for the submit step.
pub async fn run<S: AnchorStore, O: AnchorOutbox, K: Clock>(
    store: &S,
    outbox: &O,
    clock: &K,
    config: &WorkerConfig,
    report: &mut TickReport,
) -> Result<Vec<DigestWork>, AnchoringError> {
    let works = outbox.poll(config.poll_limit).await?;
    for work in &works {
        let existing = match store.get(&work.digest_id).await {
            Ok(found) => found,
            Err(e) => {
                report.errors.push(UpgradeFault::Store(e));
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
) -> Result<(), AnchoringError> {
    let Some(now) = now_or_report(clock, report) else {
        return Ok(());
    };
    let input = RequestInput {
        ledger: work.ledger.clone(),
        digest_id: work.digest_id.clone(),
        root: work.digest.root,
    };
    let (anchor, event) = request(input, now);
    // A conflict means someone else stored it first: skipped this tick (ANC-11.4).
    if save_or_skip(store, &anchor, None, report).await? {
        report.events.push(event);
    }
    Ok(())
}
