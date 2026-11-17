//! Route handlers. Each parses, calls one `Backend` method and maps the result
//! (API-1.5, design D4).
use kyrbeis_ledger::domain::journal::LedgerId;

pub mod blocks;
pub mod digests;
pub mod documents;
pub mod head;
pub mod health;
pub mod ledgers;
pub mod proofs;
pub mod table;
pub mod verify;

pub(crate) fn ledger_id(raw: String) -> LedgerId {
    LedgerId::new(raw)
}
