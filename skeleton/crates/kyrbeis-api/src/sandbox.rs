//! Sandbox wiring pieces: client address resolution and the rate-limit gate.
use crate::clock::LoopClock;
use crate::http::error::ApiError;
use crate::http::state::AppState;
use axum::Json;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::HeaderMap;
use kyrbeis_sandbox::domain::notice::NOTICE;
use kyrbeis_sandbox::domain::rate_limit::RateLimiter;
use serde_json::{Value, json};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use subtle::ConstantTimeEq;

/// The visitor address. When `trusted` (the deploy sits behind a proxy that
/// sets the header), `True-Client-IP` wins if it parses as an address; else
/// the socket peer, else `0.0.0.0`. Untrusted, the header is ignored because
/// a client can write to it. `X-Forwarded-For` is never read.
pub fn client_ip(headers: &HeaderMap, socket: Option<SocketAddr>, trusted: bool) -> IpAddr {
    let from_header = headers
        .get("true-client-ip")
        .filter(|_| trusted)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<IpAddr>().ok());
    from_header
        .or_else(|| socket.map(|s| s.ip()))
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
}

/// The visitor address named by the web proxy: used only when a proxy key is
/// configured, `x-kyrbeis-proxy-key` equals it (constant time) and
/// `x-kyrbeis-client-ip` parses as an address. Anything else is `None`, so the
/// caller falls back to `client_ip`; a wrong key is never an error.
pub fn proxied_ip(headers: &HeaderMap, key: Option<&str>) -> Option<IpAddr> {
    let key = key?;
    let sent = headers.get("x-kyrbeis-proxy-key")?;
    if !bool::from(sent.as_bytes().ct_eq(key.as_bytes())) {
        return None;
    }
    headers
        .get("x-kyrbeis-client-ip")?
        .to_str()
        .ok()?
        .parse()
        .ok()
}

/// Per-address request limit for `POST /sandbox`, timed by the loop clock.
pub struct SandboxGate {
    pub limiter: Mutex<RateLimiter>,
    pub clock: Arc<dyn LoopClock>,
}

impl SandboxGate {
    pub fn new(clock: Arc<dyn LoopClock>) -> Self {
        Self {
            limiter: Mutex::new(RateLimiter::new()),
            clock,
        }
    }

    /// True when the request may proceed. A poisoned lock is recovered: the
    /// limiter holds only timestamps, so its state stays usable.
    pub fn admit(&self, ip: IpAddr) -> bool {
        let now = self.clock.now_secs();
        self.limiter
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .admit(ip, now)
    }
}
/// `POST /sandbox`: no body, no token. A disabled sandbox answers 503 before
/// anything is counted; a refused request creates nothing.
pub async fn create_sandbox(
    State(s): State<AppState>,
    headers: HeaderMap,
    request: Request,
) -> Result<Json<Value>, ApiError> {
    if !s.backend.sandbox_enabled() {
        return Err(ApiError::sandbox_disabled());
    }
    // axum 0.8 has no `Option<ConnectInfo>` extractor; read the extension.
    let socket = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0);
    let ip = proxied_ip(&headers, s.sandbox_proxy_key.as_deref())
        .unwrap_or_else(|| client_ip(&headers, socket, s.trusted_proxy));
    if !s.gate.admit(ip) {
        return Err(ApiError::sandbox_rate_limited());
    }
    // The command returns only the id; `NOTICE` is a fixed text S1.1 requires.
    let id = s.backend.create_sandbox().await?;
    Ok(Json(
        json!({ "sandbox_ledger_id": id.as_str(), "notice": NOTICE }),
    ))
}
