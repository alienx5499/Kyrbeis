//! The composition root (API-1.2, CFG-1): the only file that builds the
//! production adapters. Everything else sees `Backend` and the ports.
use crate::catalog_pg::PgCatalog;
use crate::clock::SystemClock;
use crate::config::{Config, MirrorConfig};
use crate::ids::UuidIds;
use kyrbeis_anchoring::app::config::WorkerConfig;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::state::{BlockHeader, RetryBudget};
use kyrbeis_btc_headers::dual::DualSourceHeaders;
use kyrbeis_btc_headers::esplora::EsploraSource;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_mirror::dir::DirMirror;
use kyrbeis_mirror::git::GitMirror;
use kyrbeis_mirror::git_config::{DEFAULT_API_BASE, GitConfig};
use kyrbeis_ots::client::CalendarClient;
use kyrbeis_pg::{PgAnchorOutbox, PgAnchorStore, PgDigestStore, PgJournalStore};
use std::sync::Arc;
use std::time::Duration;

const HTTP_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_RESPONSE: usize = 1 << 20;
const POLL_LIMIT: u32 = 50;
const MAX_ATTEMPTS: u32 = 20;
const MAX_AGE_SECS: u64 = 7 * 86_400;

/// Why the process could not be wired. Names the part, never a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComposeError {
    NoDatabaseUrl,
    Database,
    Adapter(&'static str),
}

impl std::fmt::Display for ComposeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoDatabaseUrl => f.write_str("DATABASE_URL is not set"),
            Self::Database => f.write_str("could not connect to or migrate the database"),
            Self::Adapter(name) => write!(f, "could not build the {name} adapter"),
        }
    }
}

impl std::error::Error for ComposeError {}

/// The mirror chosen by configuration, behind one concrete type.
pub enum AnyMirror {
    Dir(DirMirror),
    Git(GitMirror),
}

impl Mirror for AnyMirror {
    async fn publish(&self, entry: &MirrorEntry) -> Result<(), AppError> {
        match self {
            Self::Dir(m) => m.publish(entry).await,
            Self::Git(m) => m.publish(entry).await,
        }
    }

    async fn entries(&self, ledger: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        match self {
            Self::Dir(m) => m.entries(ledger).await,
            Self::Git(m) => m.entries(ledger).await,
        }
    }
}

/// Both header sources behind a shared handle, so the worker and verification
/// use the same instance. Disagreement is reported by `DualSourceHeaders`.
#[derive(Clone)]
pub struct SharedHeaders(Arc<DualSourceHeaders<EsploraSource, EsploraSource>>);

impl BitcoinHeaders for SharedHeaders {
    async fn header(&self, height: u64) -> Result<Option<BlockHeader>, AppError> {
        self.0.header(height).await
    }
}

type PgWorker =
    AnchorWorker<PgAnchorStore, PgAnchorOutbox, CalendarClient, SharedHeaders, SystemClock>;

/// Production wiring: Postgres stores, public calendars, two header sources.
pub struct PgWiring {
    journal: PgJournalStore,
    digests: PgDigestStore,
    anchors: PgAnchorStore,
    mirror: AnyMirror,
    headers: SharedHeaders,
    clock: SystemClock,
    ids: UuidIds,
    catalog: PgCatalog,
    worker: PgWorker,
}

crate::impl_backend!(PgWiring);

fn build_mirror(cfg: &MirrorConfig) -> Result<AnyMirror, ComposeError> {
    match cfg {
        MirrorConfig::Dir(dir) => Ok(AnyMirror::Dir(DirMirror::new(dir.clone()))),
        MirrorConfig::Git { repo, token } => {
            let git = GitConfig::new(repo.clone(), token.clone(), DEFAULT_API_BASE.to_string())
                .map_err(|_| ComposeError::Adapter("mirror"))?;
            GitMirror::new(git, HTTP_TIMEOUT, MAX_RESPONSE)
                .map(AnyMirror::Git)
                .map_err(|_| ComposeError::Adapter("mirror"))
        }
    }
}

fn build_headers(cfg: &Config) -> Result<SharedHeaders, ComposeError> {
    let source = |url: &str| {
        EsploraSource::new(url.to_string(), HTTP_TIMEOUT, MAX_RESPONSE)
            .map_err(|_| ComposeError::Adapter("headers"))
    };
    let dual = DualSourceHeaders::new(source(&cfg.headers_url_a)?, source(&cfg.headers_url_b)?);
    Ok(SharedHeaders(Arc::new(dual)))
}

/// Connects, migrates and builds the production backend. The database URL is
/// read by `kyrbeis_pg::connect` from the environment, so `Config` is only
/// checked for its presence here.
pub async fn build(cfg: &Config) -> Result<Arc<PgWiring>, ComposeError> {
    if cfg.database_url.is_none() {
        return Err(ComposeError::NoDatabaseUrl);
    }
    let pool = kyrbeis_pg::connect()
        .await
        .map_err(|_| ComposeError::Database)?;
    kyrbeis_pg::migrate(&pool)
        .await
        .map_err(|_| ComposeError::Database)?;
    let headers = build_headers(cfg)?;
    let calendar = CalendarClient::with_defaults(HTTP_TIMEOUT, MAX_RESPONSE)
        .map_err(|_| ComposeError::Adapter("calendar"))?;
    let anchors = PgAnchorStore::new(pool.clone());
    let worker = AnchorWorker::new(
        anchors.clone(),
        PgAnchorOutbox::new(pool.clone()),
        calendar,
        headers.clone(),
        SystemClock,
        WorkerConfig {
            budget: RetryBudget {
                max_attempts: MAX_ATTEMPTS,
                max_age_secs: MAX_AGE_SECS,
            },
            poll_limit: POLL_LIMIT,
        },
    );
    Ok(Arc::new(PgWiring {
        journal: PgJournalStore::new(pool.clone()),
        digests: PgDigestStore::new(pool.clone()),
        anchors,
        mirror: build_mirror(&cfg.mirror)?,
        headers,
        clock: SystemClock,
        ids: UuidIds,
        catalog: PgCatalog::new(pool),
        worker,
    }))
}
