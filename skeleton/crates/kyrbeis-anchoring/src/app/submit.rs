//! Submit step of a tick (ANC-6.4, ANC-7.1 to ANC-7.3, ANC-11.3): at most one
//! submission per ledger, for its oldest `Requested` anchor, once the gap since
//! the ledger's last submission has passed.
use super::config::{SUBMISSION_GAP_SECS, WorkerConfig};
use super::error::AnchoringError;
use super::fault::UpgradeFault;
use super::ports::{AnchorOutbox, AnchorStore, DigestWork};
use super::report::TickReport;
use super::retry::{fail_attempt, now_or_report, save_or_skip};
use crate::domain::anchor::Anchor;
use crate::domain::state::AnchorState;
use crate::domain::submission::{SubmissionResult, record_submission};
use kyrbeis_ledger::Clock;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_ots::calendar::Calendar;

/// Submit for every ledger that is allowed one. Per-anchor problems go into
/// `report.errors`; only a failed ack or a non-conflict store error aborts.
pub async fn run<S: AnchorStore, O: AnchorOutbox, C: Calendar, K: Clock>(
    store: &S,
    outbox: &O,
    calendar: &C,
    clock: &K,
    config: &WorkerConfig,
    mut works: Vec<DigestWork>,
    report: &mut TickReport,
) -> Result<(), AnchoringError> {
    let Some(now) = now_or_report(clock, report) else {
        return Ok(());
    };
    works.sort_by_key(|w| w.outbox_id);
    let mut done: Vec<LedgerId> = Vec::new();
    for work in &works {
        if done.contains(&work.ledger) {
            continue;
        }
        let anchor = match store.get(&work.digest_id).await {
            Ok(Some(a)) if matches!(a.state, AnchorState::Requested) => a,
            Ok(_) => continue,
            Err(e) => {
                report.errors.push(UpgradeFault::Store(e));
                continue;
            }
        };
        // The ledger's oldest Requested anchor: decide for the whole ledger.
        done.push(work.ledger.clone());
        let last = match store.last_submitted_at(&work.ledger).await {
            Ok(l) => l,
            Err(e) => {
                report.errors.push(UpgradeFault::Store(e));
                continue;
            }
        };
        if last.is_some_and(|t| now < t.saturating_add(SUBMISSION_GAP_SECS)) {
            continue;
        }
        let ctx = Ctx {
            store,
            outbox,
            config,
            now,
        };
        submit_one(&ctx, calendar, work, anchor, report).await?;
    }
    Ok(())
}

struct Ctx<'a, S, O> {
    store: &'a S,
    outbox: &'a O,
    config: &'a WorkerConfig,
    now: u64,
}

async fn submit_one<S: AnchorStore, O: AnchorOutbox, C: Calendar>(
    ctx: &Ctx<'_, S, O>,
    calendar: &C,
    work: &DigestWork,
    anchor: Anchor,
    report: &mut TickReport,
) -> Result<(), AnchoringError> {
    let outcome = match calendar.submit(&anchor.root).await {
        Ok(receipts) => {
            let result = SubmissionResult {
                root: anchor.root,
                receipts,
            };
            record_submission(&anchor, result, ctx.now)
                .map_err(|e| (UpgradeFault::Domain(e), e.text()))
        }
        Err(e) => Err((UpgradeFault::Calendar, e.text())),
    };
    match outcome {
        Ok((next, event)) => {
            if save_or_skip(ctx.store, &next, Some(anchor.version), report).await? {
                report.events.push(event);
                ctx.outbox.ack(work.outbox_id).await?;
            }
        }
        Err((fault, kind)) => {
            let text = fault.to_string();
            report.errors.push(fault);
            report.fail(&anchor.digest_id, "calendar submit", kind);
            // ANC-6.4 / ANC-11.3: a failed submission counts against the budget.
            if fail_attempt(ctx.store, ctx.config, ctx.now, &anchor, text, report).await? {
                ctx.outbox.ack(work.outbox_id).await?;
            }
        }
    }
    Ok(())
}
