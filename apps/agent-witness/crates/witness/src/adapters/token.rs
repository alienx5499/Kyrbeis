//! The Api_Token: never printed, never displayed (W7.4).

use std::fmt;

/// A bearer token. `Debug` prints `[redacted]`; there is no `Display`.
#[derive(Clone)]
pub struct Token(String);

impl Token {
    pub fn new(value: String) -> Self {
        Token(value)
    }

    /// The raw value. Only the HTTP adapter may call this.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_hides_value_and_expose_returns_it() {
        let t = Token::new("secret-abc".to_string());
        assert_eq!(format!("{t:?}"), "[redacted]");
        assert_eq!(t.expose(), "secret-abc");
    }
}
