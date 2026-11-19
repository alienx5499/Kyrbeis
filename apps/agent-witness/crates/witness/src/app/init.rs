//! Init use case: make sure the ledger and its tables exist, then report the Ledger_Id
//! (W6.1, W6.2).

use super::port::{LedgerId, Port, PortError, Table};

/// Creates the ledger (only when no Ledger_Id is configured) and the tables `sessions` and
/// `actions` in it. An already existing table counts as created.
///
/// `existing` is the Ledger_Id from `AGENT_WITNESS_LEDGER_ID`, if any; when it is `Some` and
/// non-empty, that ledger is reused and returned.
pub async fn init(port: &impl Port, existing: Option<&str>) -> Result<LedgerId, PortError> {
    let ledger = match existing {
        Some(id) if !id.is_empty() => LedgerId(id.to_string()),
        _ => port.create_ledger().await?,
    };
    for table in [Table::Sessions, Table::Actions] {
        port.create_table(&ledger, table).await?;
    }
    Ok(ledger)
}

/// Text printed by the init command: the Ledger_Id and how to store it.
pub fn render(id: &LedgerId) -> String {
    format!(
        "Ledger_Id: {}\nIf this ledger was newly created, store it as AGENT_WITNESS_LEDGER_ID in .env.",
        id.0
    )
}
