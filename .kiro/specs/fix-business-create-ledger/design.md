# Bugfix Design Document

## Overview

`HttpPort` (adapter layer, `apps/invoice-trail/crates/invoices/src/adapters/http_port.rs`) now remembers the id returned by `create_ledger` when it was built with no ledger id. The application layer (`create_business`), the `Port` trait and the composition root (`main.rs`) do not change.

## Glossary

- **Configured id**: the ledger id passed to `HttpPort::new`, taken from `INVOICE_TRAIL_LEDGER_ID`.
- **First run**: `business create` with no configured id.

## Bug Details

### Bug Condition

```pascal
FUNCTION isBugCondition(X)
  INPUT: X, a call sequence on one HttpPort
  OUTPUT: boolean
  RETURN X.configuredId IS NONE
     AND X CONTAINS create_ledger THEN create_table
END FUNCTION
```

Counterexample: `business create --gstin 27AAAAA0000A1Z5` against the real router gave `Port(Rejected("no_ledger"))` from the first `create_table`.

## Expected Behavior

Section 2 of `bugfix.md`. Unchanged behaviour is section 3.

## Hypothesized Root Cause

Confirmed by reading the code: `ledger_path` reads only the configured id, and `create_ledger` does not store the id it receives. The fake port hides this because it ignores the ledger id.

## Fix Implementation

In `http_port.rs` the field `ledger` becomes `Mutex<Option<String>>`. `create_ledger` stores the new id only when the field is empty. `ledger_path` reads the field. A configured id is never replaced. The lock is not held across an await.

## Testing Strategy

| Test | Where | Shows |
| --- | --- | --- |
| `business_create_makes_ledger_and_tables` | `skeleton/crates/kyrbeis-api/tests/business_create.rs` | real router, memory backend: ledger and both tables exist, no `no_ledger` |
| `unconfigured_port_uses_the_ledger_it_created` | `apps/invoice-trail/crates/invoices/tests/http_ledger_id.rs` | table path uses the new id |
| `configured_ledger_id_is_kept_after_create_ledger` | same file | a configured id is not replaced |

The first test lives in the `kyrbeis-api` test binary because the structure test of the invoices crate forbids any `kyrbeis-*` dependency under `apps/invoice-trail`. `kyrbeis-api` takes `invoices` as a dev-dependency only.

## Correctness Properties

Property 1: Tables go into the new ledger
*For any* valid GSTIN and no configured id, after `create_business` the ledger holds the tables `invoices` and `index`.
**Validates: Requirements 2.1**

Property 2: A configured id is kept
*For any* configured id, `create_ledger` followed by a table call uses the configured id.
**Validates: Requirements 3.1**
