//! Git mirror configuration from the environment.

use std::fmt;

use crate::error::MirrorError;
use crate::secret::Secret;

const REPO_VAR: &str = "KYRBEIS_MIRROR_REPO";
const TOKEN_VAR: &str = "KYRBEIS_MIRROR_TOKEN";
/// Default GitHub REST API base.
pub const DEFAULT_API_BASE: &str = "https://api.github.com";

/// Target repository (`owner/name`), token and API base.
pub struct GitConfig {
    repo: String,
    token: Secret,
    api_base: String,
}

impl GitConfig {
    /// Reads `KYRBEIS_MIRROR_REPO` and `KYRBEIS_MIRROR_TOKEN` from the process environment.
    pub fn from_env() -> Result<Self, MirrorError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Same as `from_env` with an injected variable lookup.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, MirrorError> {
        let repo = get(REPO_VAR).ok_or(MirrorError::Config(REPO_VAR))?;
        let token = get(TOKEN_VAR).ok_or(MirrorError::Config(TOKEN_VAR))?;
        Self::new(repo, token, DEFAULT_API_BASE.to_string())
    }

    pub fn new(repo: String, token: String, api_base: String) -> Result<Self, MirrorError> {
        if !valid_repo(&repo) {
            return Err(MirrorError::Config(REPO_VAR));
        }
        Ok(GitConfig {
            repo,
            token: Secret::new(token),
            api_base,
        })
    }

    pub fn repo(&self) -> &str {
        &self.repo
    }

    pub fn api_base(&self) -> &str {
        &self.api_base
    }

    #[allow(dead_code)]
    pub(crate) fn token(&self) -> &Secret {
        &self.token
    }
}

fn valid_repo(s: &str) -> bool {
    let mut parts = s.split('/');
    let (Some(owner), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let ok = |p: &str| {
        !p.is_empty()
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    };
    ok(owner) && ok(name)
}

impl fmt::Debug for GitConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GitConfig")
            .field("repo", &self.repo)
            .field("api_base", &self.api_base)
            .finish_non_exhaustive()
    }
}
