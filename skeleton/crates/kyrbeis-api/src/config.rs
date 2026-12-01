//! Configuration read only from the environment (CFG-1).
//!
//! Secrets (database URL, write token, mirror token, proxy key) never appear in Debug
//! output or error text.

use std::fmt;

const DEFAULT_HEADERS_A: &str = "https://mempool.space";
const DEFAULT_HEADERS_B: &str = "https://blockstream.info";
const DEFAULT_ADDR: &str = "0.0.0.0:8080";
/// A shorter proxy key is treated as unset.
const MIN_PROXY_KEY_LEN: usize = 32;

/// Where the public mirror is kept.
#[derive(Clone, PartialEq, Eq)]
pub enum MirrorConfig {
    /// A directory on disk.
    Dir(String),
    /// A git repository with an access token.
    Git { repo: String, token: String },
}

impl fmt::Debug for MirrorConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dir(_) => f.write_str("Dir([redacted])"),
            Self::Git { .. } => f.write_str("Git([redacted])"),
        }
    }
}

/// Why the configuration was refused. Names the variable, never its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// Neither `KYRBEIS_MIRROR_DIR` nor `KYRBEIS_MIRROR_REPO` is set.
    NoMirror,
    /// `KYRBEIS_MIRROR_REPO` is set without `KYRBEIS_MIRROR_TOKEN`.
    MissingMirrorToken,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoMirror => {
                f.write_str("set KYRBEIS_MIRROR_DIR or KYRBEIS_MIRROR_REPO to configure a mirror")
            }
            Self::MissingMirrorToken => {
                f.write_str("KYRBEIS_MIRROR_REPO needs KYRBEIS_MIRROR_TOKEN")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

/// Runtime configuration of the API process.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    pub database_url: Option<String>,
    pub token: Option<String>,
    pub sandbox_database_url: Option<String>,
    pub console_origins: Vec<String>,
    pub mirror: MirrorConfig,
    pub headers_url_a: String,
    pub headers_url_b: String,
    /// True only when `KYRBEIS_TRUSTED_PROXY` is exactly `1`.
    pub trusted_proxy: bool,
    /// Where the HTTP server listens (`KYRBEIS_API_ADDR`).
    pub listen_addr: String,
    /// Shared secret of the web proxy (`KYRBEIS_SANDBOX_PROXY_KEY`), at least 32 bytes.
    pub sandbox_proxy_key: Option<String>,
    /// Where `GET /` redirects (`KYRBEIS_HOME_URL`); unset leaves `/` a 404.
    pub home_url: Option<String>,
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field(
                "database_url",
                &self.database_url.as_ref().map(|_| "[redacted]"),
            )
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .field(
                "sandbox_database_url",
                &self.sandbox_database_url.as_ref().map(|_| "[redacted]"),
            )
            .field("console_origins", &self.console_origins)
            .field("mirror", &self.mirror)
            .field("headers_url_a", &self.headers_url_a)
            .field("headers_url_b", &self.headers_url_b)
            .field("trusted_proxy", &self.trusted_proxy)
            .field("listen_addr", &self.listen_addr)
            .field(
                "sandbox_proxy_key",
                &self.sandbox_proxy_key.as_ref().map(|_| "[redacted]"),
            )
            .field("home_url", &self.home_url)
            .finish()
    }
}

impl Config {
    /// Read the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    /// Build from any variable lookup. Empty values count as unset.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |k: &str| get(k).filter(|v| !v.is_empty());
        let repo = get("KYRBEIS_MIRROR_REPO");
        let token = get("KYRBEIS_MIRROR_TOKEN");
        let mirror = match (get("KYRBEIS_MIRROR_DIR"), repo, token) {
            (_, Some(_), None) => return Err(ConfigError::MissingMirrorToken),
            (Some(dir), _, _) => MirrorConfig::Dir(dir),
            (None, Some(repo), Some(token)) => MirrorConfig::Git { repo, token },
            (None, None, _) => return Err(ConfigError::NoMirror),
        };
        Ok(Self {
            database_url: get("DATABASE_URL"),
            token: get("KYRBEIS_API_TOKEN"),
            sandbox_database_url: get("KYRBEIS_SANDBOX_DATABASE_URL"),
            console_origins: get("KYRBEIS_CONSOLE_ORIGINS")
                .map(|v| split_origins(&v))
                .unwrap_or_default(),
            mirror,
            headers_url_a: get("KYRBEIS_HEADERS_URL_A").unwrap_or_else(|| DEFAULT_HEADERS_A.into()),
            headers_url_b: get("KYRBEIS_HEADERS_URL_B").unwrap_or_else(|| DEFAULT_HEADERS_B.into()),
            trusted_proxy: get("KYRBEIS_TRUSTED_PROXY").as_deref() == Some("1"),
            listen_addr: get("KYRBEIS_API_ADDR").unwrap_or_else(|| DEFAULT_ADDR.into()),
            sandbox_proxy_key: get("KYRBEIS_SANDBOX_PROXY_KEY")
                .filter(|k| k.len() >= MIN_PROXY_KEY_LEN),
            // Only an absolute https address, so a typo cannot redirect to a path.
            home_url: get("KYRBEIS_HOME_URL").filter(|u| u.starts_with("https://")),
        })
    }
}

fn split_origins(list: &str) -> Vec<String> {
    list.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}
