//! GSTIN and State_Code (requirements I7.1 to I7.3). Pure, no IO.

use super::error::DomainError;

/// Two-digit state code: 01 to 38, 97 or 99.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StateCode(u8);

const TWO_DIGITS: &str = "00010203040506070809101112131415161718192021222324252627282930313233343536373839\
40414243444546474849505152535455565758596061626364656667686970717273747576777879\
8081828384858687888990919293949596979899";

impl StateCode {
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let bytes = text.as_bytes();
        if bytes.len() != 2 || !bytes.iter().all(u8::is_ascii_digit) {
            return Err(DomainError::BadStateCode);
        }
        let number = (bytes[0] - b'0') * 10 + (bytes[1] - b'0');
        if matches!(number, 1..=38 | 97 | 99) {
            Ok(Self(number))
        } else {
            Err(DomainError::BadStateCode)
        }
    }

    pub fn as_str(&self) -> &'static str {
        let at = usize::from(self.0) * 2;
        &TWO_DIGITS[at..at + 2]
    }
}

/// A 15-character GSTIN of the standard shape. The check character is not verified.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Gstin(String);

impl Gstin {
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        let b = text.as_bytes();
        if b.len() != 15 || !shape_ok(b) {
            return Err(DomainError::BadGstin);
        }
        StateCode::parse(&text[..2]).map_err(|_| DomainError::BadGstin)?;
        Ok(Self(text.to_owned()))
    }

    pub fn parse_optional(text: Option<&str>) -> Result<Option<Self>, DomainError> {
        text.map(Self::parse).transpose()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn state_code(&self) -> StateCode {
        let b = self.0.as_bytes();
        StateCode((b[0] - b'0') * 10 + (b[1] - b'0'))
    }
}

fn shape_ok(b: &[u8]) -> bool {
    let upper = |c: u8| c.is_ascii_uppercase();
    let digit = |c: u8| c.is_ascii_digit();
    b[..2].iter().all(|&c| digit(c))
        && b[2..7].iter().all(|&c| upper(c))
        && b[7..11].iter().all(|&c| digit(c))
        && upper(b[11])
        && (matches!(b[12], b'1'..=b'9') || upper(b[12]))
        && b[13] == b'Z'
        && (digit(b[14]) || upper(b[14]))
}
