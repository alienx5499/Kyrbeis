//! Append-only decision. Pure: no IO, no async.
//!
//! Rows, in order (MIR-2, MIR-3):
//! 1. `same_size == new` -> `NoChange`
//! 2. equal except `old.ots == None` and `new.ots` is `Some` -> `AddProof`
//! 3. any other `same_size` -> `Conflicting`
//! 4. no `latest`, or `new.tree_size > latest.tree_size` -> `Append`
//! 5. otherwise -> `NotAppend`

use crate::error::MirrorError;
use kyrbeis_anchoring::app::mirror::MirrorEntry;

/// What an adapter should write after a successful decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Append,
    AddProof,
    NoChange,
}

/// Decides how `new` relates to the entries already mirrored.
pub fn decide(
    latest: Option<&MirrorEntry>,
    same_size: Option<&MirrorEntry>,
    new: &MirrorEntry,
) -> Result<Plan, MirrorError> {
    if let Some(old) = same_size {
        if old == new {
            return Ok(Plan::NoChange);
        }
        if old.ots.is_none() && new.ots.is_some() {
            let stripped = MirrorEntry {
                ots: None,
                ..new.clone()
            };
            if *old == stripped {
                return Ok(Plan::AddProof);
            }
        }
        return Err(MirrorError::Conflicting);
    }
    match latest {
        None => Ok(Plan::Append),
        Some(l) if new.tree_size > l.tree_size => Ok(Plan::Append),
        Some(_) => Err(MirrorError::NotAppend),
    }
}
