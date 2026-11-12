//! A UTC timestamp with whole seconds: `YYYY-MM-DDTHH:MM:SSZ`.
use super::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UtcSeconds(String);

fn num(b: &[u8]) -> Option<u32> {
    if !b.iter().all(u8::is_ascii_digit) {
        return None;
    }
    b.iter()
        .try_fold(0u32, |a, d| Some(a * 10 + u32::from(d - b'0')))
}

fn is_leap(y: u32) -> bool {
    (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400)
}

fn days_in(y: u32, m: u32) -> u32 {
    match m {
        2 if is_leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn valid(s: &str) -> Option<()> {
    let b = s.as_bytes();
    if b.len() != 20 {
        return None;
    }
    let seps = [
        (4, b'-'),
        (7, b'-'),
        (10, b'T'),
        (13, b':'),
        (16, b':'),
        (19, b'Z'),
    ];
    if seps.iter().any(|&(i, c)| b[i] != c) {
        return None;
    }
    let (y, mo, d) = (num(&b[0..4])?, num(&b[5..7])?, num(&b[8..10])?);
    let (h, mi, se) = (num(&b[11..13])?, num(&b[14..16])?, num(&b[17..19])?);
    let ok =
        (1..=12).contains(&mo) && d >= 1 && d <= days_in(y, mo) && h < 24 && mi < 60 && se < 60;
    ok.then_some(())
}

impl UtcSeconds {
    pub fn parse(s: &str) -> Result<Self, DomainError> {
        valid(s)
            .map(|()| Self(s.to_string()))
            .ok_or(DomainError::new("at"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_days_and_ranges() {
        assert!(UtcSeconds::parse("2024-02-29T00:00:00Z").is_ok());
        assert!(UtcSeconds::parse("2026-02-29T00:00:00Z").is_err());
        assert!(UtcSeconds::parse("2026-04-31T00:00:00Z").is_err());
        assert!(UtcSeconds::parse("2026-01-01T00:60:00Z").is_err());
        assert!(UtcSeconds::parse("2026-01-01T00:00:60Z").is_err());
        assert!(UtcSeconds::parse("2026-00-10T00:00:00Z").is_err());
        assert!(UtcSeconds::parse("+026-01-01T00:00:00Z").is_err());
    }
}
