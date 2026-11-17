# Implementation Plan

## Overview

Fix `business create` so that the tables are created in the ledger just created. Tests first.

## Tasks

- [x] 1. Write the failing test `business_create_makes_ledger_and_tables`
  - File `skeleton/crates/kyrbeis-api/tests/business_create.rs`, run with `cargo test -p kyrbeis-api --test it business_create_makes`.
  - First failing line: `create business: Port(Rejected("no_ledger"))` at `business_create.rs:44:51`.
  - _Requirements: 1.1, 2.1, 2.3_
- [x] 2. Fix `HttpPort` so `create_ledger` stores the new id when none is configured
  - File `apps/invoice-trail/crates/invoices/src/adapters/http_port.rs`.
  - _Requirements: 2.1, 2.2_
- [x] 3. Add adapter tests for both id cases
  - `unconfigured_port_uses_the_ledger_it_created` and `configured_ledger_id_is_kept_after_create_ledger` in `apps/invoice-trail/crates/invoices/tests/http_ledger_id.rs`.
  - _Requirements: 2.1, 3.1_
- [x] 4. Run the checks
  - `business_create_makes_ledger_and_tables` passes, the invoices crate tests pass, clippy `-D warnings` and `cargo fmt --check` are clean.
  - _Requirements: 3.1, 3.2, 3.3, 3.4_

## Notes

The test `business_create_makes_ledger_and_tables` lives in the `kyrbeis-api` test binary because the invoices crate may not depend on any `kyrbeis-*` crate.
