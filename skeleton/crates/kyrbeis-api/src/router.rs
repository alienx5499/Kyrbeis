//! Builds the Axum router from the route table (API-2, design D3).
//! Layer order: CORS (outermost), then auth on write routes, then the body
//! extractor inside each handler.
use crate::backend::Backend;
use crate::http::auth::{AuthState, require_token};
use crate::http::cors::cors_layer;
use crate::http::error::ApiError;
use crate::http::state::{AppState, HttpConfig};
use crate::routes::table::route_table;
use axum::Router;
use axum::middleware::from_fn_with_state;
use axum::response::IntoResponse;
use std::sync::Arc;
use tower_http::catch_panic::CatchPanicLayer;

pub fn router(backend: Arc<dyn Backend>, cfg: &HttpConfig) -> Router {
    let auth = AuthState::new(cfg.token.as_deref());
    let mut app = Router::new();
    for def in route_table() {
        let handler = if def.write {
            def.handler
                .route_layer(from_fn_with_state(auth.clone(), require_token))
        } else {
            def.handler
        };
        app = app.route(def.path, handler);
    }
    let app = app
        .layer(CatchPanicLayer::custom(|_| {
            ApiError::internal().into_response()
        }))
        .with_state(AppState { backend });
    match cors_layer(&cfg.cors_origins) {
        Some(cors) => app.layer(cors),
        None => app,
    }
}
