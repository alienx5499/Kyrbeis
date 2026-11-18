//! The `witness` binary: parses commands, reads the environment, builds the adapters
//! and calls the application layer. The only place adapters are constructed (W10.2).

mod clock;

use std::process::ExitCode;

use witness::adapters::file_source::FileSource;
use witness::adapters::http_port::HttpPort;
use witness::adapters::line_json::parse_line;
use witness::adapters::repo_paths::RepoPaths;
use witness::app::config::{Config, ConfigError};
use witness::app::init;
use witness::app::replay::{self, exit_code};
use witness::domain::UtcSeconds;

const DEFAULT_JOURNAL: &str = "witness.local.jsonl";
const USAGE: &str = "usage: witness init | witness replay [file]";

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("init") if args.len() == 1 => run_init().await,
        Some("replay") if args.len() <= 2 => {
            run_replay(args.get(1).map_or(DEFAULT_JOURNAL, String::as_str)).await
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn load(result: Result<Config, ConfigError>) -> Result<Config, ExitCode> {
    result.map_err(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}

fn port(cfg: &Config) -> HttpPort {
    HttpPort::new(&cfg.api_url, cfg.token.clone(), Some(cfg.ledger_id.clone()))
}

async fn run_init() -> ExitCode {
    let cfg = match load(Config::from_env_for_init(process_env)) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let existing = Some(cfg.ledger_id.as_str()).filter(|l| !l.is_empty());
    match init::init(&port(&cfg), existing).await {
        Ok(id) => {
            println!("{}", init::render(&id));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("init failed: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn run_replay(file: &str) -> ExitCode {
    let cfg = match load(Config::from_env(process_env)) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let now = || UtcSeconds::parse(&clock::now_utc()).expect("clock yields valid UTC seconds");
    let Ok(root) = std::env::current_dir() else {
        eprintln!("cannot read the current directory");
        return ExitCode::FAILURE;
    };
    let paths = RepoPaths::new(root);
    let result = replay::replay(
        &port(&cfg),
        &FileSource::new(file),
        &paths,
        &parse_line,
        &now,
    )
    .await;
    match &result {
        Ok(report) => print!("{}", report.render()),
        Err(failure) => eprint!("{}", failure.render()),
    }
    ExitCode::from(exit_code(&result) as u8)
}

/// The process environment, read only here at the edge.
fn process_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}
