---
inclusion: always
---
# Testing rules

- Write the failing test first, run it, then implement.
- Never fake a test: no `assert!(true)`, no skipped assertions, no mocks that return the expected answer. A test that cannot fail is a bug.
- Property tests run at least 256 cases; keep every counterexample seed in `tests/regressions/` and open a bugfix spec for real bugs.
- Integration tests are modules of `tests/main.rs` (one test binary per crate; `http`-feature tests go in `tests/http.rs`). Run one file's tests with `cargo nextest run -p <crate> --test it <module>::`.
- Lint with Biome: `pnpm lint` must pass before a commit; no rule is switched off, a suppression needs a `biome-ignore` comment with its reason.
- Run everything, including database tests, with `pnpm test:all` (needs Docker; starts a throwaway Postgres and removes it).
