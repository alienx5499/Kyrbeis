---
inclusion: always
---
# Nothing secret in this repository

This repository, including the whole `.kiro/` folder, is public.

- Never write secrets anywhere in the repo: no API keys, tokens, passwords, database URLs, private keys, emails or personal file paths.
- Two URL forms hold no secret and are allowed: the password-less `localhost` URL of the CI Postgres service container, and obviously fake values on reserved hosts (such as `db.example`) in tests that prove a value is redacted.
- MCP and app configuration reference secrets only by variable name, for example `${DATABASE_URL}` or `${GITHUB_TOKEN}`; the values live in a local `.env` that is gitignored.
- Hooks and agents that log activity store tool names, repo-relative paths and SHA-256 hashes only; paths outside the repo and paths matching `.env*`, `*.pem`, `*.key` become `[redacted]`.
- Build journal entries describe what was built, never machine details, credentials or private data.
- If a secret is ever written by mistake, stop, remove it, and rotate it; do not just delete it in a later commit.
