//! The composition root (API-1.2, CFG-1): the only file that builds the
//! production adapters. Everything else sees `Backend` and the ports.
use crate::backend::Backend;
use crate::catalog::Catalog;
use crate::clock::{LoopClock, SystemClock, SystemLoopClock};
use crate::config::{Config, MirrorConfig};
use crate::ids::UuidIds;
use crate::sandbox_routed::RoutedBackend;
use kyrbeis_anchoring::app::config::WorkerConfig;
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_anchoring::app::worker::AnchorWorker;
use kyrbeis_anchoring::domain::state::{BlockHeader, RetryBudget};
use kyrbeis_btc_headers::cache::CachedHeaders;
use kyrbeis_btc_headers::dual::DualSourceHeaders;
use kyrbeis_btc_headers::esplora::EsploraSource;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::app::CachedLeaves;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_mirror::dir::DirMirror;
use kyrbeis_mirror::git::GitMirror;
use kyrbeis_mirror::git_config::{DEFAULT_API_BASE, GitConfig};
use kyrbeis_ots::client::CalendarClient;
use kyrbeis_pg::sandbox::{
    PgSandboxRegistry, PgTamperer, SandboxDigests, SandboxJournal, connect_sandbox_schema,
    connect_url,
};
use kyrbeis_pg::{PgAnchorOutbox, PgAnchorStore, PgCatalog, PgDigestStore, PgJournalStore};
use std::sync::Arc;
use std::time::Duration;

const HTTP_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_RESPONSE: usize = 1 << 20;
/// Deep headers kept in memory (64 bytes each).
const HEADER_CACHE: usize = 4096;
/// Tree sizes whose leaf hashes proofs keep in memory (32 bytes per leaf).
const LEAF_CACHE: usize = 4;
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
/// use the same instance. Disagreement is reported by `DualSourceHeaders`;
/// deep headers are kept in memory by `CachedHeaders`.
#[derive(Clone)]
pub struct SharedHeaders(Arc<CachedHeaders<DualSourceHeaders<EsploraSource, EsploraSource>>>);

impl BitcoinHeaders for SharedHeaders {
    async fn header(&self, height: u64) -> Result<Option<BlockHeader>, AnchoringError> {
        self.0.header(height).await
    }
}

/// The loops' catalog over the ledger ids in Postgres (design D2).
impl Catalog for PgCatalog {
    async fn ledger_ids(&self) -> Result<Vec<LedgerId>, AppError> {
        self.list_ledger_ids().await
    }
}

type PgWorker =
    AnchorWorker<PgAnchorStore, PgAnchorOutbox, CalendarClient, SharedHeaders, SystemClock>;

/// Production wiring: Postgres stores, public calendars, two header sources.
pub struct PgWiring {
    journal: CachedLeaves<PgJournalStore>,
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

/// The sandbox side: schema-scoped stores, the registry and the tamper pool.
pub struct PgSandbox {
    journal: SandboxJournal,
    digests: SandboxDigests,
    registry: PgSandboxRegistry,
    tamper: PgTamperer,
    clock: SystemClock,
    ids: UuidIds,
}

crate::impl_sandbox_part!(PgSandbox);

/// The tamper pool is lazy: a wrong Sandbox_Url shows on `POST /sandbox`
/// only, never at startup.
async fn build_sandbox(db_url: &str, url: &str) -> Result<PgSandbox, ComposeError> {
    let schema_pool = connect_sandbox_schema(db_url)
        .await
        .map_err(|_| ComposeError::Database)?;
    let tamper_pool = connect_url(url).map_err(|_| ComposeError::Adapter("sandbox"))?;
    Ok(PgSandbox {
        journal: SandboxJournal::new(schema_pool.clone()),
        digests: SandboxDigests::new(schema_pool.clone()),
        registry: PgSandboxRegistry::new(schema_pool),
        tamper: PgTamperer::new(tamper_pool),
        clock: SystemClock,
        ids: UuidIds,
    })
}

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
    Ok(SharedHeaders(Arc::new(CachedHeaders::new(
        dual,
        HEADER_CACHE,
    ))))
}

/// Connects, migrates and builds the production backend. The database URL is
/// taken from `Config` and passed to the adapters.
/// The wall clock that times the loops and the sandbox rate limit.
pub fn loop_clock() -> Arc<dyn LoopClock> {
    Arc::new(SystemLoopClock)
}

pub async fn build(cfg: &Config) -> Result<Arc<dyn Backend>, ComposeError> {
    let Some(db_url) = cfg.database_url.as_deref() else {
        return Err(ComposeError::NoDatabaseUrl);
    };
    let pool = kyrbeis_pg::connect(db_url)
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
    let wiring = Arc::new(PgWiring {
        journal: CachedLeaves::new(PgJournalStore::new(pool.clone()), LEAF_CACHE),
        digests: PgDigestStore::new(pool.clone()),
        anchors,
        mirror: build_mirror(&cfg.mirror)?,
        headers,
        clock: SystemClock,
        ids: UuidIds,
        catalog: PgCatalog::new(pool),
        worker,
    });
    match cfg.sandbox_database_url.as_deref() {
        None => Ok(wiring),
        Some(url) => {
            let sandbox = Arc::new(build_sandbox(db_url, url).await?);
            Ok(Arc::new(RoutedBackend::new(wiring, sandbox)))
        }
    }
}
