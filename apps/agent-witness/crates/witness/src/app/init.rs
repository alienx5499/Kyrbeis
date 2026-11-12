//! Init use case: make sure the ledger and its tables exist, then report the Ledger_Id
//! (W6.1, W6.2).

use super::port::{LedgerId, Port, PortError};

/// Creates the ledger (only when the adapter has no configured Ledger_Id) and the tables
/// `sessions` and `actions`. An already existing table counts as created.
///
/// `existing` is the Ledger_Id from `AGENT_WITNESS_LEDGER_ID`, if any. When it is `Some` and
/// non-empty, the adapter reuses that ledger, so after `port.init()` succeeds the returned id
/// is the configured one. Otherwise the id returned by the Port is used.
pub async fn init(port: &impl Port, existing: Option<&str>) -> Result<LedgerId, PortError> {
    let created = port.init().await?;
    match existing {
        Some(id) if !id.is_empty() => Ok(LedgerId(id.to_string())),
        _ => Ok(created),
    }
}

/// Text printed by the init command: the Ledger_Id and how to store it.
pub fn render(id: &LedgerId) -> String {
    format!(
        "Ledger_Id: {}\nIf this ledger was newly created, store it as AGENT_WITNESS_LEDGER_ID in .env.",
        id.0
    )
}
