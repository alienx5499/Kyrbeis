---
inclusion: manual
---
# Scaffold a new app (use with /scaffold-app)

Creates `apps/<name>/` with the reference layout and the Kit. `<name>` is kebab-case, 1 to 64 characters. The same script runs when `apps/<name>/APP.md` is created.

Run from the repo root, replacing `<name>`:

node scripts/scaffold-app.mjs <name>

It refuses, and writes nothing, if the name is invalid, the path leaves `apps/`, or the app already holds a file other than `APP.md`.
