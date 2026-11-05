//! Submit step of a tick (ANC-6.4, ANC-7.1 to ANC-7.3, ANC-11.3): at most one
//! submission per ledger, for its oldest `Requested` anchor, once the gap since
//! the ledger's last submission has passed.
use super::config::{SUBMISSION_GAP_SECS, WorkerConfig};
use super::ports::{AnchorOutbox, AnchorStore, DigestWork};
use super::report::TickReport;
use crate::domain::anchor::Anchor;
use crate::domain::failure::{mark_failed, record_attempt_failure};
use crate::domain::state::AnchorState;
use crate::domain::submission::{SubmissionResult, record_submission};
use crate::domain::time::parse_utc;
use kyrbeis_ledger::domain::journal::{JournalError, LedgerId};
use kyrbeis_ledger::{AppError, Clock};
use kyrbeis_ots::calendar::Calendar;

fn is_conflict(e: &AppError) -> bool {
    matches!(e, AppError::Journal(JournalError::VersionConflict))
}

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
) -> Result<(), AppError> {
    let now = match parse_utc(&clock.now()) {
        Ok(t) => t,
        Err(e) => {
            report.errors.push(format!("submit clock: {e}"));
            return Ok(());
        }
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
                report.errors.push(format!("submit get: {e}"));
                continue;
            }
        };
        // The ledger's oldest Requested anchor: decide for the whole ledger.
        done.push(work.ledger.clone());
        let last = match store.last_submitted_at(&work.ledger).await {
            Ok(l) => l,
            Err(e) => {
                report.errors.push(format!("submit last_submitted_at: {e}"));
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
) -> Result<(), AppError> {
    let outcome = match calendar.submit(&anchor.root).await {
        Ok(receipts) => {
            let result = SubmissionResult {
                root: anchor.root,
                receipts,
            };
            record_submission(&anchor, result, ctx.now).map_err(|e| e.to_string())
        }
        Err(e) => Err(e.to_string()),
    };
    match outcome {
        Ok((next, event)) => {
            if save(ctx.store, &anchor, &next, report).await? {
                report.events.push(event);
                ctx.outbox.ack(work.outbox_id).await?;
            }
        }
        Err(text) => {
            report
                .errors
                .push(format!("submit {}: {text}", work.digest_id.as_str()));
            fail_attempt(ctx, work, &anchor, text, report).await?;
        }
    }
    Ok(())
}

/// ANC-6.4 / ANC-11.3: count the attempt, then try to give up (ANC-6.3).
async fn fail_attempt<S: AnchorStore, O: AnchorOutbox>(
    ctx: &Ctx<'_, S, O>,
    work: &DigestWork,
    anchor: &Anchor,
    text: String,
    report: &mut TickReport,
) -> Result<(), AppError> {
    let Ok(counted) = record_attempt_failure(anchor, text) else {
        return Ok(());
    };
    if !save(ctx.store, anchor, &counted, report).await? {
        return Ok(());
    }
    // BudgetNotReached is the normal "not yet" answer, not an error.
    if let Ok((failed, event)) = mark_failed(&counted, ctx.config.budget, ctx.now)
        && save(ctx.store, &counted, &failed, report).await?
    {
        report.events.push(event);
        ctx.outbox.ack(work.outbox_id).await?;
    }
    Ok(())
}

/// Save `next` over `prev`. A version conflict reloads, skips and returns
/// `false` (ANC-11.4); any other store error aborts the tick.
async fn save<S: AnchorStore>(
    store: &S,
    prev: &Anchor,
    next: &Anchor,
    report: &mut TickReport,
) -> Result<bool, AppError> {
    match store.save(next, Some(prev.version)).await {
        Ok(()) => Ok(true),
        Err(e) if is_conflict(&e) => {
            report.errors.push(format!("submit save: {e}"));
            if let Err(e) = store.get(&prev.digest_id).await {
                report.errors.push(format!("submit reload: {e}"));
            }
            Ok(false)
        }
        Err(e) => Err(e),
    }
}
