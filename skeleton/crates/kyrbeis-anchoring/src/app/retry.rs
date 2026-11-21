//! Rules every tick step shares: read the clock, save under the conflict rule, and count a
//! failed attempt against the retry budget.
use super::config::WorkerConfig;
use super::error::AnchoringError;
use super::fault::UpgradeFault;
use super::ports::AnchorStore;
use super::report::TickReport;
use crate::domain::anchor::Anchor;
use crate::domain::failure::{mark_failed, record_attempt_failure};
use crate::domain::time::parse_utc;
use kyrbeis_ledger::Clock;

/// The clock as epoch seconds, or `None` after reporting a domain fault; the step then
/// does nothing this tick.
pub(super) fn now_or_report<K: Clock>(clock: &K, report: &mut TickReport) -> Option<u64> {
    parse_utc(&clock.now())
        .map_err(|e| report.errors.push(UpgradeFault::Domain(e)))
        .ok()
}

/// Save `next` with `expected` as the stored version. A version conflict is reported and the
/// anchor is skipped this tick by returning `false` (ANC-11.4). There is no reload here: the
/// next tick reads every anchor fresh, so a reloaded copy would never be used. Any other store
/// error aborts the tick.
pub(super) async fn save_or_skip<S: AnchorStore>(
    store: &S,
    next: &Anchor,
    expected: Option<u64>,
    report: &mut TickReport,
) -> Result<bool, AnchoringError> {
    match store.save(next, expected).await {
        Ok(()) => Ok(true),
        Err(AnchoringError::StoreConflict) => {
            report.fail(&next.digest_id, "store", "version conflict");
            report
                .errors
                .push(UpgradeFault::Store(AnchoringError::StoreConflict));
            Ok(false)
        }
        Err(e) => Err(e),
    }
}

/// ANC-6.3: count the attempt, then try to give up. `BudgetNotReached` is the normal "not
/// yet" answer, not an error. Returns `true` when the anchor was saved as failed; its event
/// is already in `report`.
pub(super) async fn fail_attempt<S: AnchorStore>(
    store: &S,
    config: &WorkerConfig,
    now: u64,
    anchor: &Anchor,
    text: String,
    report: &mut TickReport,
) -> Result<bool, AnchoringError> {
    let Ok(counted) = record_attempt_failure(anchor, text) else {
        return Ok(false);
    };
    if !save_or_skip(store, &counted, Some(anchor.version), report).await? {
        return Ok(false);
    }
    let Ok((failed, event)) = mark_failed(&counted, config.budget, now) else {
        return Ok(false);
    };
    if !save_or_skip(store, &failed, Some(counted.version), report).await? {
        return Ok(false);
    }
    report.events.push(event);
    Ok(true)
}
