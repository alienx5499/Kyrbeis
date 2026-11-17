---
inclusion: always
---
# Structure rules for an app built on the skeleton

Replace `<name>` with your app name (kebab-case). Your app lives in `apps/<name>/`.

- Layers: domain code has no IO and no async. Application services depend only on ports (traits). Adapters depend inward.
- Each program has exactly one composition root where concrete types are wired together: the binary's `main.rs` for the crate, and the page files for the web app.
- Commands and queries are separate. A command handler returns only an id or an error. A query handler never writes.
- The app reaches the ledger only through its published API, through a translation layer inside the app. It never imports a `kyrbeis-*` adapter crate or reads the database.
- The web app is read-only: it sends GET requests and never writes to the ledger.
- Depend on traits, not concrete types. Small files with one responsibility; no file over 300 lines.
- Layout of the app:
  - `apps/<name>/crates/<name>/` with `domain`, `app` and `adapters` modules, one binary, and one test binary at `tests/main.rs`.
  - `apps/<name>/web/` with a translation layer in `src/lib/`.
  - `apps/<name>/.kiro/` holds this Kit.
- Do not edit `skeleton/`. If the skeleton must change, open that change on its own.
- Repo rules that also apply: `.kiro/steering/structure.md`.
