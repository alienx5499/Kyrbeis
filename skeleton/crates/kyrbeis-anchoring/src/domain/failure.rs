//! Attempt failures and the `mark_failed` command. The domain has no default
//! retry budget; the caller supplies one (ANC-6.1).
use super::anchor::Anchor;
use super::error::AnchorError;
use super::events::AnchorEvent;
use super::state::{AnchorState, RetryBudget};

fn is_open(a: &Anchor) -> bool {
    matches!(
        a.state,
        AnchorState::Requested | AnchorState::Pending { .. }
    )
}

/// Count one failed attempt and remember its error. No event, but the version
/// grows so two writers counting from the same row conflict instead of one
/// overwriting the other. `Confirmed` and `Failed` anchors are refused.
pub fn record_attempt_failure(a: &Anchor, error: String) -> Result<Anchor, AnchorError> {
    if !is_open(a) {
        return Err(AnchorError::InvalidState);
    }
    let mut next = a.clone();
    next.attempts = next.attempts.saturating_add(1);
    next.last_error = Some(error);
    next.version += 1;
    Ok(next)
}

/// Move an open anchor to `Failed` once both the attempt count and the age
/// have reached the budget. The reason is the last recorded error text.
pub fn mark_failed(
    a: &Anchor,
    budget: RetryBudget,
    now: u64,
) -> Result<(Anchor, AnchorEvent), AnchorError> {
    if !is_open(a) {
        return Err(AnchorError::InvalidState);
    }
    let old_enough = now
        .checked_sub(a.requested_at)
        .is_some_and(|age| age >= budget.max_age_secs);
    if a.attempts < budget.max_attempts || !old_enough {
        return Err(AnchorError::BudgetNotReached);
    }
    let reason = a.last_error.clone().unwrap_or_default();
    let mut next = a.clone();
    next.state = AnchorState::Failed {
        reason: reason.clone(),
    };
    next.version += 1;
    let event = AnchorEvent::AnchorFailed {
        digest_id: a.digest_id.clone(),
        reason,
    };
    Ok((next, event))
}
