//! Money as integer paisa and tax rates as integer basis points. No floats.
use super::error::DomainError;

/// Amounts of this many paisa or more (either sign) are rejected.
const LIMIT: u128 = 1 << 53;

/// An amount in integer paisa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paisa(pub i64);

/// A tax rate in basis points (100 bps = 1%).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bps(pub u32);

impl Paisa {
    /// Parse `-?(0|[1-9]\d*)(\.\d{1,2})?` into paisa.
    pub fn parse_rupees(text: &str) -> Result<Paisa, DomainError> {
        let (negative, body) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (int_part, frac_part) = match body.split_once('.') {
            Some((i, f)) => (i, Some(f)),
            None => (body, None),
        };
        let int_ok = !int_part.is_empty()
            && int_part.bytes().all(|b| b.is_ascii_digit())
            && (int_part == "0" || !int_part.starts_with('0'));
        let frac_ok =
            frac_part.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()));
        if !int_ok || !frac_ok {
            return Err(DomainError::MalformedAmount);
        }
        let frac = frac_part.unwrap_or("");
        if frac.len() > 2 {
            return Err(DomainError::TooManyDecimals);
        }
        let mut rupees: u128 = 0;
        for b in int_part.bytes() {
            // Clamp so huge inputs cannot overflow; any clamped value is out of range anyway.
            rupees = (rupees * 10 + u128::from(b - b'0')).min(LIMIT);
        }
        let mut fraction: u128 = 0;
        for b in frac.bytes() {
            fraction = fraction * 10 + u128::from(b - b'0');
        }
        if frac.len() == 1 {
            fraction *= 10;
        }
        let total = rupees * 100 + fraction;
        if total >= LIMIT {
            return Err(DomainError::AmountOutOfRange);
        }
        let value = i64::try_from(total).map_err(|_| DomainError::AmountOutOfRange)?;
        Ok(Paisa(if negative { -value } else { value }))
    }

    /// Format as rupees with exactly two decimals, such as "12.00" or "-0.05".
    pub fn to_rupees_string(&self) -> String {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        format!("{sign}{}.{:02}", abs / 100, abs % 100)
    }
}
