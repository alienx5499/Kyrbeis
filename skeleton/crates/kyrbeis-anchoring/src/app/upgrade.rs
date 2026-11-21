//! Upgrade and fail steps of a tick (ANC-5.1, ANC-5.2, ANC-6.3, ANC-11.1).
//!
//! For each pending anchor the calendars are asked for an upgraded proof. The
//! first answer is parsed and verified to learn the Bitcoin heights it claims,
//! those headers are fetched, and the domain `upgrade` decides. A refusal or a
//! calendar failure counts as an attempt failure, then `mark_failed` is tried.
//! The outbox event of a settled anchor is acknowledged by the next intake,
//! which acknowledges every anchor that is no longer `Requested`.
use super::config::WorkerConfig;
use super::error::AnchoringError;
use super::fault::UpgradeFault;
use super::ports::{AnchorStore, BitcoinHeaders};
use super::report::TickReport;
use super::retry::{fail_attempt, now_or_report, save_or_skip};
use crate::domain::anchor::Anchor;
use crate::domain::state::{AnchorState, BlockHeader};
use crate::domain::upgrade::{UpgradeResult, upgrade};
use kyrbeis_ledger::Clock;
use kyrbeis_ots::calendar::Calendar;
use kyrbeis_ots::error::OtsError;
use kyrbeis_ots::proof::Attestation;
use std::collections::BTreeMap;

/// What asking the calendars produced.
enum Answer {
    /// Every calendar said "not yet".
    NotYet,
    /// The first proof any calendar returned.
    Proof(Vec<u8>),
    /// A calendar failed and none returned a proof.
    Failed(OtsError),
}

/// A refused attempt: the fault, the step that failed and its error kind.
type Refusal = (UpgradeFault, String, String);

fn refusal(fault: UpgradeFault, step: &str) -> Refusal {
    let kind = fault.to_string();
    (fault, step.to_string(), kind)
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
) -> Result<(), AnchoringError> {
    let Some(now) = now_or_report(clock, report) else {
        return Ok(());
    };
    for anchor in store.list_pending(config.poll_limit).await? {
        let outcome = match ask(calendar, &anchor).await {
            Answer::NotYet => continue,
            Answer::Failed(e) => Err((
                UpgradeFault::Calendar,
                "calendar upgrade".to_string(),
                e.text().to_string(),
            )),
            Answer::Proof(bytes) => confirm(headers, &anchor, bytes).await,
        };
        match outcome {
            Ok((next, event)) => {
                if save_or_skip(store, &next, Some(anchor.version), report).await? {
                    report.events.push(event);
                }
            }
            Err((fault, step, kind)) => {
                let text = fault.to_string();
                report.errors.push(fault);
                report.fail(&anchor.digest_id, &step, &kind);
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
            Err(e) => failure = Some(e),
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
) -> Result<(Anchor, crate::domain::events::AnchorEvent), Refusal> {
    let proof = kyrbeis_ots::parse::parse(&proof_bytes)
        .map_err(|_| refusal(UpgradeFault::Parse, "verify"))?;
    let reached = kyrbeis_ots::verify::verify(&proof, &anchor.root)
        .map_err(|_| refusal(UpgradeFault::Verify, "verify"))?;
    let mut found: BTreeMap<u64, BlockHeader> = BTreeMap::new();
    // The last header fault, so a refusal can name the source that failed.
    let mut header_fault = None;
    for r in &reached {
        let Attestation::Bitcoin { height } = r.attestation else {
            continue;
        };
        if found.contains_key(&height) {
            continue;
        }
        match headers.header(height).await {
            Ok(Some(h)) => {
                found.insert(height, h);
            }
            Ok(None) => {}
            Err(e) => header_fault = Some(e),
        }
    }
    let result = UpgradeResult {
        root: anchor.root,
        proof_bytes,
    };
    upgrade(anchor, result, &found).map_err(|e| {
        let fault = UpgradeFault::Domain(e);
        match header_fault {
            Some(AnchoringError::HeaderSource { source, kind }) => {
                (fault, format!("header source {source}"), kind)
            }
            Some(other) => (fault, "header".to_string(), other.to_string()),
            None => refusal(fault, "verify"),
        }
    })
}
