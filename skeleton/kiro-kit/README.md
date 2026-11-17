# Kyrbeis Kit

A small `.kiro` folder that a new app on the skeleton inherits: four steering files, two hooks and one agent.

The Kit assumes the repo root is the workspace root, because the hooks run the shared scripts in `.kiro/hooks/scripts/` by repo-relative path. The Kit holds no copy of those scripts.

## Copy steps

1. Copy this folder to `apps/<name>/.kiro`, where `<name>` is your app name.
2. In `agents/app-builder.md` and in the steering `fileMatchPattern` lines, replace `<name>` with your app name.
3. Open the repo root in Kiro. Keep the shared hooks in `.kiro/hooks` as they are.
4. Check that `node --test scripts/kiro-kit-files.test.mjs` still passes for the Kit itself.

`scripts/scaffold-app.mjs <name>` copies the Kit into `apps/<name>/.kiro-kit/` for you.

## What is inside

- `steering/`: `hashing.md`, `structure.md`, `language.md`, `money.md`.
- `hooks/`: `witness.json` and `secret-guard.json`.
- `agents/`: `app-builder.md`, which writes only under `apps/<name>/`.

## Privacy

Context7 sends library names and queries to a third-party service.
