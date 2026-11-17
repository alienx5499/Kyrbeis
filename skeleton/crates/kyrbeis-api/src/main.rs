//! Process entry: load configuration, compose, spawn the loops, serve.
use kyrbeis_api::backend::Backend;
use kyrbeis_api::compose;
use kyrbeis_api::config::Config;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::loops::runner::spawn_loops;
use kyrbeis_api::router::router_with_clock;
use std::process::ExitCode;
use std::sync::Arc;

const DEFAULT_ADDR: &str = "0.0.0.0:8080";

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            // Messages name a variable or a part, never a value.
            eprintln!("kyrbeis-api: {msg}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    let cfg = Config::from_env().map_err(|e| e.to_string())?;
    let backend: Arc<dyn Backend> = compose::build(&cfg).await.map_err(|e| e.to_string())?;
    let http = HttpConfig {
        token: cfg.token.clone(),
        cors_origins: cfg.console_origins.clone(),
        trusted_proxy: cfg.trusted_proxy,
    };
    // Loops run as separate tasks; a failing pass never stops the server.
    let clock = compose::loop_clock();
    let _loops = spawn_loops(Arc::clone(&backend), Arc::clone(&clock));
    let addr = std::env::var("KYRBEIS_API_ADDR").unwrap_or_else(|_| DEFAULT_ADDR.to_string());
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|_| "could not bind the listen address".to_string())?;
    let app = router_with_clock(backend, &http, clock)
        .into_make_service_with_connect_info::<std::net::SocketAddr>();
    axum::serve(listener, app)
        .await
        .map_err(|_| "server stopped".to_string())
}
