//! Per-financial-year index of invoices, capped at 5000 entries (F8).
use super::error::DomainError;
use super::fy::FinancialYear;
use super::money::Paisa;
use serde_json::{Map, Value, json};

/// Most entries one index document may hold.
pub const MAX_ENTRIES: usize = 5000;

/// One line of the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexEntry {
    pub invoice_id: String,
    pub number: String,
    pub date: String,
    pub buyer: String,
    pub total: Paisa,
    pub status: String,
    pub kind: String,
}

/// The index of one financial year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub financial_year: u16,
    entries: Vec<IndexEntry>,
}

impl Index {
    pub fn new(fy: FinancialYear) -> Self {
        Self {
            financial_year: fy.start_year(),
            entries: Vec::new(),
        }
    }

    pub fn entries(&self) -> &[IndexEntry] {
        &self.entries
    }

    /// Append an entry; fails with `IndexFull` at the cap.
    pub fn push(&mut self, entry: IndexEntry) -> Result<(), DomainError> {
        if self.entries.len() >= MAX_ENTRIES {
            return Err(DomainError::IndexFull);
        }
        self.entries.push(entry);
        Ok(())
    }

    /// Replace the entry with the same `invoice_id`; returns false if none exists.
    pub fn replace(&mut self, entry: IndexEntry) -> bool {
        match self
            .entries
            .iter_mut()
            .find(|e| e.invoice_id == entry.invoice_id)
        {
            Some(slot) => {
                *slot = entry;
                true
            }
            None => false,
        }
    }

    /// Document body: money as paisa strings.
    pub fn to_json(&self) -> Value {
        let entries: Vec<Value> = self
            .entries
            .iter()
            .map(|e| {
                json!({
                    "invoice_id": e.invoice_id, "number": e.number, "date": e.date,
                    "buyer": e.buyer, "total": e.total.0.to_string(),
                    "status": e.status, "kind": e.kind,
                })
            })
            .collect();
        json!({ "kind": "index", "financial_year": self.financial_year, "entries": entries })
    }

    pub fn from_json(value: &Value) -> Result<Self, DomainError> {
        let bad = || DomainError::BadIndex;
        let obj = value.as_object().ok_or_else(bad)?;
        if obj.get("kind").and_then(Value::as_str) != Some("index") {
            return Err(bad());
        }
        let year = obj
            .get("financial_year")
            .and_then(Value::as_u64)
            .ok_or_else(bad)?;
        let year = u16::try_from(year).map_err(|_| bad())?;
        let list = obj
            .get("entries")
            .and_then(Value::as_array)
            .ok_or_else(bad)?;
        if list.len() > MAX_ENTRIES {
            return Err(DomainError::IndexFull);
        }
        let entries = list.iter().map(entry_from_json).collect::<Result<_, _>>()?;
        Ok(Self {
            financial_year: year,
            entries,
        })
    }
}

fn entry_from_json(value: &Value) -> Result<IndexEntry, DomainError> {
    let obj: &Map<String, Value> = value.as_object().ok_or(DomainError::BadIndex)?;
    let text = |key: &str| {
        obj.get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(DomainError::BadIndex)
    };
    let total = text("total")?
        .parse::<i64>()
        .map_err(|_| DomainError::BadIndex)?;
    Ok(IndexEntry {
        invoice_id: text("invoice_id")?,
        number: text("number")?,
        date: text("date")?,
        buyer: text("buyer")?,
        total: Paisa(total),
        status: text("status")?,
        kind: text("kind")?,
    })
}
