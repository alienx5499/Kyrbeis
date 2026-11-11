//! Shared state of the router and the HTTP part of the configuration.
use crate::backend::Backend;
use crate::sandbox::SandboxGate;
use std::fmt;
use std::sync::Arc;

/// What the router needs from `Config`. The token is applied by the
/// authorization layer; the origins by the CORS layer.
#[derive(Clone, Default)]
pub struct HttpConfig {
    pub token: Option<String>,
    pub cors_origins: Vec<String>,
}

impl fmt::Debug for HttpConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpConfig")
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .field("cors_origins", &self.cors_origins)
            .finish()
    }
}

#[derive(Clone)]
pub struct AppState {
    pub backend: Arc<dyn Backend>,
    pub gate: Arc<SandboxGate>,
}
