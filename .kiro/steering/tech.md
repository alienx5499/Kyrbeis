---
inclusion: always
---
# Tech

- Rust stable, edition 2024, one Cargo workspace. Axum for HTTP, sqlx for Postgres, proptest for property tests, sha2 for SHA-256.
- Postgres on Neon. API on Render. Console and app frontends: Next.js 16 and TypeScript on Vercel, pnpm workspaces.
- Anchoring through OpenTimestamps public calendars. No wallet, no keys, no BTC.
- Bitcoin block headers from two independent public sources (mempool.space and blockstream.info); report disagreement, never pick one silently.
- Tests first (TDD). Every property test names the requirement ID it proves, for example `// proves MRK-5`.
- Commands: `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`, `pnpm -r test`.
- Biome 2.6.8 formats and lints TypeScript, JavaScript and JSON; run `pnpm lint` (check) or `pnpm check` (fix).

#[[file:skeleton/crates/kyrbeis-api/src/routes/table.rs]]