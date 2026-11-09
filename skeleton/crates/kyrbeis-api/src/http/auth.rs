//! Write authorization (API-4). Applied to write routes only; reads skip it.
//! The supplied token is hashed and compared with the stored hash in constant
//! time (API-4.2). With no token configured every write is refused (API-4.4).
use super::error::ApiError;
use axum::extract::{Request, State};
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// SHA-256 of the write token, or `None` when writes are disabled.
#[derive(Clone, Default)]
pub struct AuthState {
    digest: Option<[u8; 32]>,
}

impl AuthState {
    /// An unset or empty token disables writes.
    pub fn new(token: Option<&str>) -> Self {
        let digest = token
            .filter(|t| !t.is_empty())
            .map(|t| Sha256::digest(t.as_bytes()).into());
        Self { digest }
    }

    fn check(&self, header: Option<&str>) -> Result<(), ApiError> {
        let Some(stored) = self.digest else {
            return Err(ApiError::write_disabled());
        };
        let supplied = header
            .and_then(|h| h.strip_prefix("Bearer "))
            .ok_or_else(ApiError::unauthorized)?;
        let hashed: [u8; 32] = Sha256::digest(supplied.as_bytes()).into();
        if bool::from(hashed.ct_eq(&stored)) {
            Ok(())
        } else {
            Err(ApiError::unauthorized())
        }
    }
}

pub async fn require_token(State(auth): State<AuthState>, req: Request, next: Next) -> Response {
    let header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    match auth.check(header) {
        Ok(()) => next.run(req).await,
        Err(e) => e.into_response(),
    }
}
