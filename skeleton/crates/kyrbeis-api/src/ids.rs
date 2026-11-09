//! The production id generator: random UUIDs in lowercase hyphenated form.
use kyrbeis_ledger::IdGenerator;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};

#[derive(Debug, Clone, Copy, Default)]
pub struct UuidIds;

impl IdGenerator for UuidIds {
    fn ledger_id(&self) -> LedgerId {
        LedgerId::new(uuid::Uuid::new_v4().to_string())
    }
    fn digest_id(&self) -> DigestId {
        DigestId::new(uuid::Uuid::new_v4().to_string())
    }
}
