# Bugfix Requirements Document

## Introduction

`invoices business create --gstin <GSTIN>` fails on a first run against the real API. This document records what the code and a test run show. Requirement IDs K3.1 to K3.8 of the kiro-kit spec cover it.

Facts from the code (`apps/invoice-trail/crates/invoices`):
- `src/main.rs` builds the port for `business create` with no ledger id: `HttpPort::new(&s.api_url, s.token, None)`, then calls `create_business`.
- `src/app/business.rs` `create_business` calls `port.create_ledger(&name)`, then `port.create_table("invoices")`, then `port.create_table("index")`.
- `src/adapters/http_port.rs` built every table path with `ledger_path`, which read only the id given to `HttpPort::new` (from `INVOICE_TRAIL_LEDGER_ID`) and returned `PortError::Rejected("no_ledger")` when it was unset. `create_ledger` returned the new id but did not store it.
- `src/app/fake.rs` `FakePort::create_table` ignores the ledger id, so the unit tests with the fake port passed and hid the defect.
- `src/app/error.rs` turns `Rejected(code)` into `the ledger rejected the request: <code>`.

Observed with the test `business_create_makes_ledger_and_tables` in `skeleton/crates/kyrbeis-api/tests/business_create.rs`, which runs the real router with the memory backend on a local port: before the fix the first failing line was `create business: Port(Rejected("no_ledger"))` at `skeleton/crates/kyrbeis-api/tests/business_create.rs:44:51`.

## Bug Analysis

### Current Behavior (Defect)

1.1 WHEN `invoices business create --gstin <GSTIN>` runs with `INVOICE_TRAIL_LEDGER_ID` unset, THEN the ledger is created, the first `create_table` call fails, and the command prints `the ledger rejected the request: no_ledger`. No table exists and the new ledger id is not printed.
1.2 The user cannot learn the id of the ledger that was just created, so the next command cannot be configured.
1.3 The tests with the fake port do not show this, because the fake does not route a table call by ledger id.

### Expected Behavior (Correct)

2.1 WHEN `invoices business create --gstin <GSTIN>` runs with no configured ledger id, THEN the system SHALL create the ledger `invoice-trail-<gstin lowercase>` and the tables `invoices` and `index` inside that ledger.
2.2 WHEN the ledger and tables are created, THEN the command SHALL print `INVOICE_TRAIL_LEDGER_ID=<new id>`.
2.3 The test `business_create_makes_ledger_and_tables` SHALL prove 2.1 against the real router with the memory backend.

### Unchanged Behavior (Regression Prevention)

3.1 WHEN a ledger id is configured, THEN every command (seed, issue, edit, cancel, digest, export and the rest) SHALL CONTINUE TO use the configured id, and `create_ledger` SHALL CONTINUE TO leave a configured id as it is.
3.2 WHEN no ledger id is configured and the command is not `business create`, THEN the CLI SHALL CONTINUE TO stop with the message that asks for `business create` first.
3.3 An existing table SHALL CONTINUE TO count as created (`table_exists`), and the bearer token SHALL CONTINUE TO go on POST requests only.
3.4 No existing assertion was weakened or removed.
