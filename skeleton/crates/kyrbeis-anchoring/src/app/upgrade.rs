//! Upgrade and fail steps of a tick (ANC-5.1, ANC-5.2, ANC-6.3, ANC-11.1).
//!
//! For each pending anchor the calendars are asked for an upgraded proof. The
//! first answer is parsed and verified to learn the Bitcoin heights it claims,
//! those headers are fetched, and the domain `upgrade` decides. A refusal or a
//! calendar failure counts as an attempt failure, then `mark_failed` is tried.
//! The outbox event of a settled anchor is acknowledged by the next intake,
//! which acknowledges every anchor that is no longer `Requested`.
use super::config::WorkerConfig;
use super::ports::{AnchorStore, BitcoinHeaders};
use super::report::TickReport;
use crate::domain::anchor::Anchor;
use crate::domain::failure::{mark_failed, record_attempt_failure};
use crate::domain::state::{AnchorState, BlockHeader};
use crate::domain::time::parse_utc;
use crate::domain::upgrade::{UpgradeResult, upgrade};
use kyrbeis_ledger::domain::journal::JournalError;
use kyrbeis_ledger::{AppError, Clock};
use kyrbeis_ots::calendar::Calendar;
use kyrbeis_ots::proof::Attestation;
use std::collections::BTreeMap;

/// What asking the calendars produced.
enum Answer {
    /// Every calendar said "not yet".
    NotYet,
    /// The first proof any calendar returned.
    Proof(Vec<u8>),
    /// A calendar failed and none returned a proof.
    Failed(String),
}

/// Run the upgrade step over every pending anchor. Per-anchor problems go into
/// `report.errors`; only a failed `list_pending` or a non-conflict store error
/// aborts the tick.
pub async fn run<S: AnchorStore, C: Calendar, H: BitcoinHeaders, K: Clock>(
    store: &S,
    calendar: &C,
    headers: &H,
    clock: &K,
    config: &WorkerConfig,
    report: &mut TickReport,
) -> Result<(), AppError> {
    let now = match parse_utc(&clock.now()) {
        Ok(t) => t,
        Err(e) => {
            report.errors.push(format!("upgrade clock: {e}"));
            return Ok(());
        }
    };
    for anchor in store.list_pending(config.poll_limit).await? {
        let outcome = match ask(calendar, &anchor).await {
            Answer::NotYet => continue,
            Answer::Failed(text) => Err(text),
            Answer::Proof(bytes) => confirm(headers, &anchor, bytes).await,
        };
        match outcome {
            Ok((next, event)) => {
                if save(store, &anchor, &next, report).await? {
                    report.events.push(event);
                }
            }
            Err(text) => {
                report
                    .errors
                    .push(format!("upgrade {}: {text}", anchor.digest_id.as_str()));
                fail_attempt(store, config, now, &anchor, text, report).await?;
            }
        }
    }
    Ok(())
}

/// Ask each receipt's calendar; the first `Some` wins.
async fn ask<C: Calendar>(calendar: &C, anchor: &Anchor) -> Answer {
    let AnchorState::Pending { receipts } = &anchor.state else {
        return Answer::NotYet;
    };
    let mut failure = None;
    for receipt in receipts {
        match calendar.upgrade(&anchor.root, receipt).await {
            Ok(Some(bytes)) => return Answer::Proof(bytes),
            Ok(None) => {}
            Err(e) => failure = Some(e.to_string()),
        }
    }
    failure.map_or(Answer::NotYet, Answer::Failed)
}

/// Fetch the headers the proof claims, then run the domain `upgrade`. A header
/// that is absent or whose source fails is left out, so the domain refuses.
async fn confirm<H: BitcoinHeaders>(
    headers: &H,
    anchor: &Anchor,
    proof_bytes: Vec<u8>,
) -> Result<(Anchor, crate::domain::events::AnchorEvent), String> {
    let proof = kyrbeis_ots::parse::parse(&proof_bytes).map_err(|e| e.to_string())?;
    let reached = kyrbeis_ots::verify::verify(&proof, &anchor.root).map_err(|e| e.to_string())?;
    let mut found: BTreeMap<u64, BlockHeader> = BTreeMap::new();
    for r in &reached {
        let Attestation::Bitcoin { height } = r.attestation else {
            continue;
        };
        if found.contains_key(&height) {
            continue;
        }
        if let Ok(Some(h)) = headers.header(height).await {
            found.insert(height, h);
        }
    }
    let result = UpgradeResult {
        root: anchor.root,
        proof_bytes,
    };
    upgrade(anchor, result, &found).map_err(|e| e.to_string())
}

/// ANC-6.3: count the attempt, then try to give up. `BudgetNotReached` is the
/// normal "not yet" answer, not an error.
async fn fail_attempt<S: AnchorStore>(
    store: &S,
    config: &WorkerConfig,
    now: u64,
    anchor: &Anchor,
    text: String,
    report: &mut TickReport,
) -> Result<(), AppError> {
    let Ok(counted) = record_attempt_failure(anchor, text) else {
        return Ok(());
    };
    if !save(store, anchor, &counted, report).await? {
        return Ok(());
    }
    if let Ok((failed, event)) = mark_failed(&counted, config.budget, now)
        && save(store, &counted, &failed, report).await?
    {
        report.events.push(event);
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
        Err(AppError::Journal(JournalError::VersionConflict)) => {
            report
                .errors
                .push("upgrade save: version conflict".to_string());
            if let Err(e) = store.get(&prev.digest_id).await {
                report.errors.push(format!("upgrade reload: {e}"));
            }
            Ok(false)
        }
        Err(e) => Err(e),
    }
}
