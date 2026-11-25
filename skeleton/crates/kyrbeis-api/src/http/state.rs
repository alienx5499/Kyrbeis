//! Shared state of the router and the HTTP part of the configuration.
use crate::backend::{Backend, LedgerReads, LedgerWrites, Verify};
use crate::sandbox::SandboxGate;
use std::fmt;
use std::sync::Arc;

/// What the router needs from `Config`. The token is applied by the
/// authorization layer; the origins by the CORS layer.
#[derive(Clone, Default)]
pub struct HttpConfig {
    pub token: Option<String>,
    pub cors_origins: Vec<String>,
    /// True when a proxy sets `True-Client-IP` (`KYRBEIS_TRUSTED_PROXY=1`).
    pub trusted_proxy: bool,
    /// When set, the web proxy may name the visitor address (`KYRBEIS_SANDBOX_PROXY_KEY`).
    pub sandbox_proxy_key: Option<String>,
}

impl fmt::Debug for HttpConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpConfig")
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .field("cors_origins", &self.cors_origins)
            .field("trusted_proxy", &self.trusted_proxy)
            .field(
                "sandbox_proxy_key",
                &self.sandbox_proxy_key.as_ref().map(|_| "[redacted]"),
            )
            .finish()
    }
}

#[derive(Clone)]
pub struct AppState {
    pub backend: Arc<dyn Backend>,
    pub gate: Arc<SandboxGate>,
    pub trusted_proxy: bool,
    pub sandbox_proxy_key: Option<Arc<str>>,
}

impl AppState {
    /// The read side of the backend, so a handler names only what it uses.
    pub fn reads(&self) -> &dyn LedgerReads {
        &*self.backend
    }

    pub fn writes(&self) -> &dyn LedgerWrites {
        &*self.backend
    }

    pub fn verifier(&self) -> &dyn Verify {
        &*self.backend
    }
}
