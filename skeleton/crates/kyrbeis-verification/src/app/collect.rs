//! Reads every port once and builds the `VerificationInputs` value.
//! Read order: mirror, digests, revisions, anchors, headers, clock.
use std::collections::{BTreeMap, BTreeSet};

use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ledger::{AppError, Clock};

use super::error::VerifyError;
use super::ports::{AnchorRead, DigestRead, HeaderRead, JournalRead, MirrorRead};
use crate::domain::{HeaderOutcome, VerificationInputs};

/// Maps one header answer. `Err` is a port failure that is not a header failure.
fn outcome(
    answer: Result<Option<kyrbeis_anchoring::domain::state::BlockHeader>, AppError>,
) -> Result<HeaderOutcome, AppError> {
    match answer {
        Ok(Some(h)) => Ok(HeaderOutcome::Found(h)),
        Ok(None) => Ok(HeaderOutcome::NotFound),
        Err(AppError::HeaderDisagreement) => Ok(HeaderOutcome::Disagree),
        Err(AppError::HeaderUnavailable) => Ok(HeaderOutcome::Unavailable),
        Err(e) => Err(e),
    }
}

/// Reads the ports in a fixed order and returns everything the rules need.
#[allow(clippy::too_many_arguments)]
pub async fn collect_inputs<J, D, A, M, H, K>(
    j: &J,
    d: &D,
    a: &A,
    m: &M,
    h: &H,
    k: &K,
    ledger: &LedgerId,
) -> Result<VerificationInputs, VerifyError>
where
    J: JournalRead,
    D: DigestRead,
    A: AnchorRead,
    M: MirrorRead,
    H: HeaderRead,
    K: Clock,
{
    let mirror = m.entries(ledger).await?;
    let digests = d.digests(ledger).await?;
    let (revisions, undecodable) = j.revisions(ledger).await?;
    let ids: BTreeSet<DigestId> = digests
        .iter()
        .map(|(id, _)| id.clone())
        .chain(mirror.iter().map(|e| e.digest_id.clone()))
        .collect();
    let mut anchors = BTreeMap::new();
    let mut heights = BTreeSet::new();
    for id in ids {
        let anchor = a.anchor(&id).await?;
        if let Some(an) = &anchor
            && let AnchorState::Confirmed { bitcoin_height, .. } = an.state
        {
            heights.insert(bitcoin_height);
        }
        anchors.insert(id, anchor);
    }
    let mut headers = BTreeMap::new();
    for height in heights {
        headers.insert(height, outcome(h.header(height).await)?);
    }
    let now = k.now();
    Ok(VerificationInputs {
        ledger: ledger.clone(),
        revisions,
        undecodable,
        digests,
        anchors,
        mirror,
        headers,
        now,
    })
}
