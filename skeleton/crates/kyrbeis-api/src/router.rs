//! Builds the Axum router from the route table (API-2, design D3).
//! Layer order: CORS (outermost), then the no-store default, then auth on
//! write routes and revalidation on ledger reads, then the body extractor
//! inside each handler.
use crate::backend::Backend;
use crate::clock::LoopClock;
use crate::compose::loop_clock;
use crate::http::auth::{AuthState, require_token};
use crate::http::cache::{default_no_store, revalidate};
use crate::http::cors::cors_layer;
use crate::http::error::ApiError;
use crate::http::state::{AppState, HttpConfig};
use crate::routes::table::route_table;
use crate::sandbox::SandboxGate;
use axum::Router;
use axum::middleware::{from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Redirect};
use axum::routing::get;
use std::sync::Arc;
use tower_http::catch_panic::CatchPanicLayer;

pub fn router(backend: Arc<dyn Backend>, cfg: &HttpConfig) -> Router {
    router_with_clock(backend, cfg, loop_clock())
}
/// Like `router`, with the clock that times the sandbox rate limit.
pub fn router_with_clock(
    backend: Arc<dyn Backend>,
    cfg: &HttpConfig,
    clock: Arc<dyn LoopClock>,
) -> Router {
    let auth = AuthState::new(cfg.token.as_deref());
    let mut app = Router::new();
    for def in route_table() {
        let handler = if def.write {
            def.handler
                .route_layer(from_fn_with_state(auth.clone(), require_token))
        } else if def.revalidate {
            def.handler.route_layer(from_fn(revalidate))
        } else {
            def.handler
        };
        app = app.route(def.path, handler);
    }
    let app = app
        .layer(CatchPanicLayer::custom(|_| {
            ApiError::internal().into_response()
        }))
        .layer(from_fn(default_no_store))
        .with_state(AppState {
            backend,
            gate: Arc::new(SandboxGate::new(clock)),
            trusted_proxy: cfg.trusted_proxy,
            sandbox_proxy_key: cfg.sandbox_proxy_key.as_deref().map(Arc::from),
        });
    match cors_layer(&cfg.cors_origins) {
        Some(cors) => app.layer(cors),
        None => app,
    }
}

/// Sends `GET /` to the web app, so the bare API address is not a 404.
/// Kept out of the route table: it is not part of the API or its OpenAPI document.
pub fn with_home(app: Router, home_url: Option<&str>) -> Router {
    match home_url {
        Some(url) => {
            let url = url.to_owned();
            app.route("/", get(move || async move { Redirect::temporary(&url) }))
        }
        None => app,
    }
}
