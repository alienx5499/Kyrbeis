//! Configuration read once from the environment through a lookup function.
use std::fmt;

use crate::app::token::Token;

const URL_VAR: &str = "KYRBEIS_API_URL";
const TOKEN_VAR: &str = "KYRBEIS_API_TOKEN";
const LEDGER_VAR: &str = "INVOICE_TRAIL_LEDGER_ID";

/// Settings for talking to the Kyrbeis API.
#[derive(Debug, Clone)]
pub struct Config {
    pub api_url: String,
    pub token: Token,
    /// Optional here: write commands do not need it.
    pub ledger_id: Option<String>,
}

/// Every required variable that is unset or empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub missing: Vec<&'static str>,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "missing required environment variables: {}",
            self.missing.join(", ")
        )
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    pub fn from_env(env: &dyn Fn(&str) -> Option<String>) -> Result<Config, ConfigError> {
        let get = |name: &str| env(name).filter(|v| !v.is_empty());
        let url = get(URL_VAR);
        let token = get(TOKEN_VAR);
        match (url, token) {
            (Some(api_url), Some(token)) => Ok(Config {
                api_url,
                token: Token::new(token),
                ledger_id: get(LEDGER_VAR),
            }),
            (url, token) => {
                let mut missing = Vec::new();
                if url.is_none() {
                    missing.push(URL_VAR);
                }
                if token.is_none() {
                    missing.push(TOKEN_VAR);
                }
                Err(ConfigError { missing })
            }
        }
    }
}
