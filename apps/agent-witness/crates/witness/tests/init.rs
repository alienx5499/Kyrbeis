//! Init use case against a recording Port (W6.1, W6.2).
//! The recording Port models the ledger contract: the ledger `agent-witness` and the tables
//! `sessions` and `actions` are created once, and "table exists" counts as success.

use std::cell::RefCell;

use witness::app::init::{init, render};
use witness::app::port::{
    DigestOutcome, IndexDoc, LedgerId, Port, PortError, SessionCommit, SessionDoc, StopCommit,
    Table,
};

const LEDGER: &str = "agent-witness";

#[derive(Default)]
struct RecordingPort {
    /// Every create call that actually changed state, in order, e.g. "ledger:agent-witness".
    creates: RefCell<Vec<String>>,
    /// Number of `create_ledger` calls.
    init_calls: RefCell<usize>,
    /// The ledger each `create_table` call named.
    table_ledgers: RefCell<Vec<String>>,
    /// When set, `create_ledger` fails with this error and creates nothing.
    fail_with: Option<PortError>,
}

impl RecordingPort {
    fn new() -> Self {
        Self::default()
    }

    fn failing(e: PortError) -> Self {
        Self {
            fail_with: Some(e),
            ..Self::default()
        }
    }

    fn ensure(&self, entry: String) {
        let mut c = self.creates.borrow_mut();
        if !c.contains(&entry) {
            c.push(entry);
        }
    }
}

impl Port for RecordingPort {
    async fn create_ledger(&self) -> Result<LedgerId, PortError> {
        *self.init_calls.borrow_mut() += 1;
        if let Some(e) = &self.fail_with {
            return Err(e.clone());
        }
        self.ensure(format!("ledger:{LEDGER}"));
        Ok(LedgerId(LEDGER.to_string()))
    }
    async fn create_table(&self, ledger: &LedgerId, table: Table) -> Result<(), PortError> {
        self.table_ledgers.borrow_mut().push(ledger.0.clone());
        let name = match table {
            Table::Sessions => "sessions",
            Table::Actions => "actions",
        };
        self.ensure(format!("table:{name}"));
        Ok(())
    }
    async fn has_action(&self, _id: &str) -> Result<bool, PortError> {
        unimplemented!()
    }
    async fn read_index(&self) -> Result<Option<IndexDoc>, PortError> {
        unimplemented!()
    }
    async fn read_session(&self, _id: &str) -> Result<Option<SessionDoc>, PortError> {
        unimplemented!()
    }
    async fn commit_session(&self, _c: SessionCommit) -> Result<(), PortError> {
        unimplemented!()
    }
    async fn commit_stop(&self, _s: StopCommit) -> Result<(), PortError> {
        unimplemented!()
    }
    async fn issue_digest(&self) -> Result<DigestOutcome, PortError> {
        unimplemented!()
    }
}

// proves W6.1
#[tokio::test]
async fn init_creates_ledger_and_tables() {
    let port = RecordingPort::new();

    let id = init(&port, None).await.expect("init succeeds");

    assert_eq!(id, LedgerId(LEDGER.to_string()));
    assert_eq!(*port.init_calls.borrow(), 1);
    assert_eq!(
        *port.creates.borrow(),
        vec![
            "ledger:agent-witness".to_string(),
            "table:sessions".to_string(),
            "table:actions".to_string(),
        ]
    );
    assert!(
        render(&id).contains(LEDGER),
        "printed text names the Ledger_Id"
    );
}

// proves W6.2
#[tokio::test]
async fn init_treats_existing_table_as_created() {
    let port = RecordingPort::new();

    let first = init(&port, None).await.expect("first init");
    let second = init(&port, None).await.expect("second init is Ok");

    assert_eq!(first, second);
    assert_eq!(*port.init_calls.borrow(), 2);
    // Nothing new was created by the second run: exactly one ledger, one of each table.
    let creates = port.creates.borrow();
    assert_eq!(creates.len(), 3);
    assert_eq!(creates.iter().filter(|e| *e == "table:sessions").count(), 1);
    assert_eq!(creates.iter().filter(|e| *e == "table:actions").count(), 1);
    assert_eq!(
        creates.iter().filter(|e| e.starts_with("ledger:")).count(),
        1
    );
    assert!(render(&second).contains(LEDGER));
}

// proves W6.1
#[tokio::test]
async fn init_propagates_port_error_unchanged() {
    let port = RecordingPort::failing(PortError::Unreachable);

    let err = init(&port, None).await.expect_err("init must fail");

    assert_eq!(err, PortError::Unreachable);
    assert_eq!(*port.init_calls.borrow(), 1);
    assert!(port.creates.borrow().is_empty());
    assert!(
        port.table_ledgers.borrow().is_empty(),
        "no table without a ledger"
    );
}

// proves W6.1
#[test]
fn render_contains_ledger_id() {
    let text = render(&LedgerId("ledger-xyz-123".to_string()));
    assert!(text.contains("ledger-xyz-123"));
}

// proves W6.1: a configured ledger id wins over the one the port returns, and an empty one does not.
#[tokio::test]
async fn init_keeps_a_configured_ledger_id() {
    let port = RecordingPort::new();
    let id = init(&port, Some("configured-ledger-7")).await.unwrap();
    assert_eq!(id, LedgerId("configured-ledger-7".to_string()));
    assert_ne!(id, LedgerId(LEDGER.to_string()));

    assert_eq!(
        *port.init_calls.borrow(),
        0,
        "a configured ledger is never created"
    );
    assert_eq!(
        *port.table_ledgers.borrow(),
        vec!["configured-ledger-7", "configured-ledger-7"],
        "tables go into the configured ledger"
    );

    let empty = init(&port, Some("")).await.unwrap();
    assert_eq!(empty, LedgerId(LEDGER.to_string()));
    assert_eq!(*port.init_calls.borrow(), 1);
}
