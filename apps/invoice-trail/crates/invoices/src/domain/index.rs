//! Per-financial-year index of invoices, capped at 5000 entries (F8).
use super::error::DomainError;
use super::fy::FinancialYear;
use super::money::Paisa;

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

    /// Rebuild an index from stored parts; the caller has checked the cap.
    pub fn from_parts(financial_year: u16, entries: Vec<IndexEntry>) -> Self {
        Self {
            financial_year,
            entries,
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
}
