//! Environment configuration (MCP-1.2, CFG-1.5). `KYRBEIS_API_URL` is required;
//! `KYRBEIS_API_TOKEN` is optional and only `record_fact` needs it. The token is
//! never printed: `Debug` shows `[redacted]`.
use std::fmt;

/// The write token. Its `Debug` never shows the value.
#[derive(Clone)]
pub struct Token(String);

impl Token {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// A missing required variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError(pub &'static str);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is required", self.0)
    }
}

impl std::error::Error for ConfigError {}

#[derive(Clone)]
pub struct Config {
    pub api_url: String,
    pub token: Option<Token>,
}

impl Config {
    /// Reads the variables through `lookup`; blank values count as unset.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |k: &str| lookup(k).filter(|v| !v.trim().is_empty());
        let api_url = get("KYRBEIS_API_URL").ok_or(ConfigError("KYRBEIS_API_URL"))?;
        let token = get("KYRBEIS_API_TOKEN").map(Token);
        Ok(Self { api_url, token })
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("api_url", &self.api_url)
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}
