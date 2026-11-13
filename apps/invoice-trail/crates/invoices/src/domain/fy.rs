//! Invoice dates and Indian financial years, April to March (requirement I4.4). Pure, no IO.

use std::fmt;

use super::error::DomainError;

/// A real calendar date written strictly as `YYYY-MM-DD`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InvoiceDate {
    year: u16,
    month: u8,
    day: u8,
}

/// A financial year, named by the calendar year in which it starts (April).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FinancialYear(u16);

impl FinancialYear {
    pub fn start_year(&self) -> u16 {
        self.0
    }
}

impl fmt::Display for FinancialYear {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl InvoiceDate {
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let b = text.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return Err(DomainError::BadDate);
        }
        let year = digits(&b[0..4])?;
        let month = digits(&b[5..7])?;
        let day = digits(&b[8..10])?;
        if year == 0 || !(1..=12).contains(&month) || day == 0 || day > days_in(year, month) {
            return Err(DomainError::BadDate);
        }
        Ok(Self {
            year: year as u16,
            month: month as u8,
            day: day as u8,
        })
    }

    pub fn as_str(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn financial_year(&self) -> FinancialYear {
        FinancialYear(if self.month >= 4 {
            self.year
        } else {
            self.year - 1
        })
    }
}

fn digits(part: &[u8]) -> Result<u32, DomainError> {
    part.iter().try_fold(0u32, |acc, &c| {
        if c.is_ascii_digit() {
            Ok(acc * 10 + u32::from(c - b'0'))
        } else {
            Err(DomainError::BadDate)
        }
    })
}

fn days_in(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
