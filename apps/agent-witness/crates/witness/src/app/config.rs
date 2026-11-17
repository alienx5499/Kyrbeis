//! Configuration from the environment (W7.1, W7.3, W7.4).

use std::fmt;

pub const API_URL_VAR: &str = "KYRBEIS_API_URL";
pub const API_TOKEN_VAR: &str = "KYRBEIS_API_TOKEN";
pub const LEDGER_ID_VAR: &str = "AGENT_WITNESS_LEDGER_ID";

/// A raw secret value. `Debug` prints `[redacted]`; there is no `Display`.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Self {
        Secret(value)
    }

    /// The raw value, handed by `main.rs` to the adapter that needs it.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// The settings Agent Witness needs. `ledger_id` is empty when loaded for `init`
/// and the variable is unset.
#[derive(Debug, Clone)]
pub struct Config {
    pub api_url: String,
    pub token: Secret,
    pub ledger_id: String,
}

/// Names of every unset or empty variable. Values are never stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub missing: Vec<&'static str>,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "missing environment variables: {}",
            self.missing.join(", ")
        )
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Read through a lookup function. Unset and empty both count as missing.
    pub fn from_env<F>(lookup: F) -> Result<Config, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        Config::load(lookup, true)
    }

    /// Like `from_env`, but `AGENT_WITNESS_LEDGER_ID` is optional (W6.1).
    pub fn from_env_for_init<F>(lookup: F) -> Result<Config, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        Config::load(lookup, false)
    }

    fn load<F>(lookup: F, ledger_required: bool) -> Result<Config, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let get = |name: &'static str| lookup(name).filter(|v| !v.is_empty());
        let (url, token, ledger) = (get(API_URL_VAR), get(API_TOKEN_VAR), get(LEDGER_ID_VAR));
        let mut missing = Vec::new();
        if url.is_none() {
            missing.push(API_URL_VAR);
        }
        if token.is_none() {
            missing.push(API_TOKEN_VAR);
        }
        if ledger.is_none() && ledger_required {
            missing.push(LEDGER_ID_VAR);
        }
        match (url, token) {
            (Some(api_url), Some(token)) if missing.is_empty() => Ok(Config {
                api_url,
                token: Secret::new(token),
                ledger_id: ledger.unwrap_or_default(),
            }),
            _ => Err(ConfigError { missing }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn all_three_missing_are_named() {
        let err = Config::from_env(lookup(&[])).unwrap_err();
        assert_eq!(err.missing, vec![API_URL_VAR, API_TOKEN_VAR, LEDGER_ID_VAR]);
        let shown = err.to_string();
        for name in [API_URL_VAR, API_TOKEN_VAR, LEDGER_ID_VAR] {
            assert!(shown.contains(name));
        }
    }

    #[test]
    fn empty_counts_as_missing() {
        let pairs = [
            (API_URL_VAR, "http://x.example"),
            (API_TOKEN_VAR, ""),
            (LEDGER_ID_VAR, "id"),
        ];
        let err = Config::from_env(lookup(&pairs)).unwrap_err();
        assert_eq!(err.missing, vec![API_TOKEN_VAR]);
    }

    #[test]
    fn values_are_not_echoed() {
        let pairs = [
            (API_URL_VAR, "http://secret-host.example"),
            (API_TOKEN_VAR, "tok-123"),
        ];
        let err = Config::from_env(lookup(&pairs)).unwrap_err();
        let shown = format!("{err} {err:?}");
        assert!(!shown.contains("secret-host") && !shown.contains("tok-123"));
    }

    #[test]
    fn complete_config_loads_and_debug_hides_token() {
        let pairs = [
            (API_URL_VAR, "http://x.example"),
            (API_TOKEN_VAR, "tok-123"),
            (LEDGER_ID_VAR, "id"),
        ];
        let cfg = Config::from_env(lookup(&pairs)).unwrap();
        assert_eq!(cfg.api_url, "http://x.example");
        assert_eq!(cfg.ledger_id, "id");
        assert_eq!(cfg.token.expose(), "tok-123");
        assert!(!format!("{cfg:?}").contains("tok-123"));
    }

    #[test]
    fn debug_hides_value_and_expose_returns_it() {
        let s = Secret::new("secret-abc".to_string());
        assert_eq!(format!("{s:?}"), "[redacted]");
        assert_eq!(s.expose(), "secret-abc");
    }

    #[test]
    fn init_needs_only_url_and_token() {
        let pairs = [
            (API_URL_VAR, "http://x.example"),
            (API_TOKEN_VAR, "tok-123"),
        ];
        let cfg = Config::from_env_for_init(lookup(&pairs)).unwrap();
        assert_eq!(cfg.ledger_id, "");
        let err = Config::from_env_for_init(lookup(&[])).unwrap_err();
        assert_eq!(err.missing, vec![API_URL_VAR, API_TOKEN_VAR]);
    }
}
