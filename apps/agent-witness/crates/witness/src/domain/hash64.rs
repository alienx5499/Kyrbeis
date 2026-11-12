//! A SHA-256 digest as 64 lowercase hex characters.
use super::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Hash64(String);

impl Hash64 {
    /// Accepts exactly 64 characters of `0-9a-f`.
    pub fn parse(s: &str) -> Result<Self, DomainError> {
        let ok = s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if ok {
            Ok(Self(s.to_string()))
        } else {
            Err(DomainError::new("hash"))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
