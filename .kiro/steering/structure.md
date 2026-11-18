---
inclusion: always
---
# Structure and architecture rules

- Layers: core code has no IO and no async; application services depend only on ports (traits); adapters depend inward; each program has exactly one composition root where concrete types are wired together: `skeleton/crates/kyrbeis-api/src/compose.rs` for the API, `main.rs` for an app's binary, and the page files for an app's web pages.
- Commands and queries are separate: a command handler returns only an id or an error; a query handler never writes.
- One crate per area of the system (`kyrbeis-ledger`, `kyrbeis-anchoring`, `kyrbeis-verification`), adapters in their own crates (`kyrbeis-pg`, `kyrbeis-ots`, `kyrbeis-btc-headers`, `kyrbeis-mirror`), shared hashing in `kyrbeis-hash`.
- Apps reach the ledger only through its published API, through a translation layer inside each app.
- Small files with one responsibility; no file over 300 lines; depend on traits, not concrete types.
- Layout: `skeleton/crates/*`, `skeleton/packages/*` (TypeScript), `skeleton/vectors/vectors.json`, `apps/agent-witness/`, `apps/invoice-trail/`, `docs/`.
- Loop and replay commands may return ids or counts, not only a single id.