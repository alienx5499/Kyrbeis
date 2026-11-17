# Implementation Plan: Agent Witness

## Overview

Build Agent Witness in the order of the design: workspace wiring, domain, ids, path redaction, configuration, application layer behind the Port, HTTP adapter, binary wiring, hook scripts, then the web app. Rust is the language of the Witness crate; TypeScript is the language of the Web_App. In every task the tests come first, then the code that makes them pass. Requirement ids (W1 to W10) refer to `requirements.md`; Property 1 refers to `design.md`.

## Execution notes

These apply to every task and are not repeated inside tasks.

- Run each task's tests once, with the narrowest target that covers them (one test file or one package).
- A run that returns -1 with no output is a timeout. Start it once in the background, read the result, and move on.
- No extra re-runs, no "show it failing" steps, and no checkpoints that wait for the user.
- If a permission rule blocks a write, stop and report the path and the exact content that was blocked.
- Test names must match the names in `requirements.md` and `design.md`.
- No secret-looking value anywhere: no key, token, password, database URL with credentials, email address or personal path.
- The executor MUST STOP before starting "Final checks" and send the user a report: tasks done, tests per task with pass counts, anything that timed out without a result, and any departure from the design.

## Tasks

- [x] 1. Workspace wiring and crate skeleton
  - [x] 1.1 Write the structure tests `no_skeleton_crate_dependency`, `files_at_most_280_lines` and `repo_edits_present` in `apps/agent-witness/crates/witness/tests/structure.rs`
    - `repo_edits_present` checks the root workspace members, `pnpm-workspace.yaml`, `.gitignore` and `.env.example` entries named in 1.2
    - _Requirements: W10.3, W10.4, W10.6, W10.7, W7.2_
  - [x] 1.2 Add the repo edits
    - Add `apps/agent-witness/crates/*` to root `Cargo.toml` members
    - Add `apps/agent-witness/web` to `pnpm-workspace.yaml`
    - Add `witness.replay.log` to `.gitignore`
    - Add `AGENT_WITNESS_LEDGER_ID=` (empty) to `.env.example`
    - Add `AGENT_WITNESS_LEDGER_ID` to `VARS` in `skeleton/crates/kyrbeis-api/tests/config.rs` and change the array length from 11 to 12 (the only allowed change under `skeleton/`)
    - _Requirements: W7.2, W10.5, W10.6, W10.7_
  - [x] 1.3 Create the `witness` crate skeleton
    - `Cargo.toml` with `tokio`, `reqwest`, `serde`, `serde_json`, `sha2`, `uuid`, `proptest` (dev) and no crate from `skeleton/crates`
    - Empty modules `domain`, `app`, `adapters` with `lib.rs` and a `main.rs` stub
    - _Requirements: W10.1, W10.3_

- [x] 2. Domain value types and Line
  - [x] 2.1 Write tests `hash64_rejects_non_lowercase_hex_and_wrong_length`, `at_requires_utc_seconds_z`, `missing_path_is_redacted`, `status_is_recorded`, `invalid_hash_field_rejected_nothing_stored` and `raw_args_never_stored` in `tests/domain_action.rs`
    - `raw_args_never_stored` builds a record from a hook payload with known text and asserts no substring of 4 or more characters appears in any field
    - _Requirements: W1.1, W1.2, W1.3, W1.4, W1.5, W1.6, W1.7, W3.1, W3.2, W3.3, W3.4_
  - [x] 2.2 Implement `domain/hash64.rs`, `domain/at.rs`, `domain/path.rs`, `domain/error.rs`
    - Errors name the offending field
    - _Requirements: W1.2, W1.3, W1.4, W1.5, W1.7_
  - [x] 2.3 Implement `domain/action.rs` and `domain/line.rs`
    - `AgentAction` has exactly tool, path, args_hash, result_hash, status, at; status is `recorded`
    - `Line` parse maps a missing `path` and `"[redacted]"` to `Redacted`
    - The domain has no IO and no async
    - _Requirements: W1.1, W1.6, W1.7, W3.1, W3.2, W3.4, W10.1_

- [x] 3. AgentSession
  - [x] 3.1 Write tests `session_only_moves_started_to_stopped` and `action_after_stop_rejected` in `tests/domain_session.rs`
    - _Requirements: W2.1, W2.2_
  - [x] 3.2 Implement `domain/session.rs`
    - Two states, one transition, `SessionStopped` error, no revision added on error
    - _Requirements: W2.1, W2.2_

- [x] 4. Identities
  - [x] 4.1 Write tests `line_id_is_sha256_of_line_bytes` and `uuid_derivation_is_valid_hyphenated_lowercase` in `tests/domain_ids.rs`
    - Include the session id derivation and `INDEX_UUID` constant
    - _Requirements: W5.2_
  - [x] 4.2 Implement `domain/ids.rs`
    - `line_id`, action UUID from the first 16 bytes, session UUID, `INDEX_UUID`
    - _Requirements: W5.2, W6.4_

- [x] 5. Path redaction
  - [x] 5.1 Create `tests/fixtures/redaction_cases.json` (raw path, expected `Repo` or `Redacted`) and write tests `repo_path_kept_in_clear`, `path_traversal_is_redacted` and `secret_file_names_redacted` in `tests/redact_path.rs`
    - `path_traversal_is_redacted` uses `../../.ssh/id_ed25519`, an absolute `.env` path outside the repo, and a symlink inside the repo pointing into a temporary folder outside it
    - Cases use fake names only
    - _Requirements: W4.1, W4.2, W4.3, W4.5_
  - [x] 5.2 Write property test `redact_path_never_rooted_or_traversing` in `tests/redact_path_property.rs`
    - **Property 1: redact_path never leaks a rooted or traversing path**
    - 256 cases, tag `// proves W4.6`, counterexample seeds in `tests/regressions/`
    - **Validates: Requirements W4.6**
  - [x] 5.3 Implement `adapters/redact_path.rs`
    - Resolve symlinks, reject outside-repo and `.env*`, `*.pem`, `*.key`; kept outside the domain
    - _Requirements: W4.1, W4.2, W4.4, W4.6_

- [x] 6. Configuration
  - [x] 6.1 Write tests `replay_without_config_writes_nothing` and `token_never_in_output` in `tests/config.rs`
    - The first asserts a non-zero exit, a stderr message naming every missing variable, and zero requests to a recording server
    - The second sets a token, fails a request, and scans stdout, stderr and error text
    - _Requirements: W7.1, W7.3, W7.4_
  - [x] 6.2 Implement `app/config.rs` and `adapters/token.rs`
    - `Config::from_env` lists all missing variables; `Token` prints `[redacted]` in `Debug` and has no `Display`
    - _Requirements: W7.1, W7.3, W7.4_

- [x] 7. Port, in-memory fake and replay
  - [x] 7.1 Write the in-memory fake Port in `tests/support/fake_port.rs` and tests `replay_local_journal_is_idempotent`, `replay_skips_invalid_lines_and_counts_them`, `replay_one_session_per_chunk_in_file_order`, `replay_stops_open_session_with_complete_actions`, `commit_failure_leaves_ledger_unchanged`, `replay_prints_report_and_exits_zero` and `replay_error_prints_partial_report` in `tests/replay.rs`
    - The fake enforces create-only, `expected_version` and atomic blocks, as the real contract does
    - _Requirements: W5.1, W5.3, W5.4, W5.5, W5.6, W2.3, W2.4, W6.8_
  - [x] 7.2 Implement `app/port.rs` (`Port`, `LineSource`, `PortError`)
    - Commands return an id or error; queries never write
    - _Requirements: W10.1_
  - [x] 7.3 Implement `app/replay.rs` and `ReplayReport`
    - Validate, skip present Lines, chunk at 1000, start and stop each session, stop an open complete session first, retry the index conflict once
    - _Requirements: W5.1, W5.2, W5.3, W5.4, W5.5, W5.6, W2.3, W2.4, W6.4, W6.5, W6.8_

- [x] 8. Init use case
  - [x] 8.1 Write tests `init_creates_ledger_and_tables` and `init_treats_existing_table_as_created` in `tests/init.rs` against the fake Port
    - _Requirements: W6.1, W6.2_
  - [x] 8.2 Implement `app/init.rs`
    - Create the ledger only when `AGENT_WITNESS_LEDGER_ID` is empty; create `sessions` and `actions`; print the Ledger_Id
    - _Requirements: W6.1, W6.2_

- [x] 9. Ledger_Adapter
  - [x] 9.1 Write tests `session_start_block_has_actions_session_and_index`, `stop_writes_new_session_revision`, `adapter_uses_only_four_routes` and `no_delete_op_sent` in `tests/http_adapter.rs` against a fake HTTP server
    - _Requirements: W6.3, W6.4, W6.5, W6.6, W6.7_
  - [x] 9.2 Implement `adapters/wire.rs`
    - Request and response JSON shapes, `{error, message}` mapping, the only place that knows API terms
    - _Requirements: W6.7, W10.1_
  - [x] 9.3 Implement `adapters/http_port.rs` and `adapters/file_source.rs`
    - Bearer token on writes only, 30 s timeout, percent-encoded segments, no token in errors
    - _Requirements: W6.3, W6.4, W6.5, W6.6, W6.7, W6.8, W7.4_

- [x] 10. Binary wiring
  - [x] 10.1 Write tests `adapters_built_only_in_main` and `domain_has_no_io_or_async` in `tests/structure.rs`
    - _Requirements: W10.1, W10.2_
  - [x] 10.2 Implement `main.rs`
    - Parse `init` and `replay [file]`, read env, build adapters, call the application, set exit codes
    - _Requirements: W5.1, W5.5, W5.6, W6.1, W7.3, W10.2_

- [x] 11. Hook scripts
  - [x] 11.1 Write node tests `hook_appends_one_line`, `hook_symlink_outside_repo_redacted`, `hook_matches_redact_path_on_shared_cases`, `stop_spawns_detached_and_returns`, `replay_failure_logged` and `hook_always_exits_zero` in `.kiro/hooks/scripts/tests/`
    - The shared-cases test reads `redaction_cases.json`
    - _Requirements: W4.5, W8.1, W8.2, W8.3, W8.4_
  - [x] 11.2 Update `witness_local.js`
    - Keep the Line fields; add the `realpath` symlink rule so the stricter result applies
    - _Requirements: W4.5, W8.1_
  - [x] 11.3 Add `witness_stop.js` and `witness_replay_wrap.js`
    - Detached spawn that returns at once; the wrapper appends a failure kind and UTC timestamp to `witness.replay.log`; every path exits 0
    - _Requirements: W8.2, W8.3, W8.4, W8.5_
  - [x] 11.4 Add `.kiro/hooks/witness.json` and delete `.kiro/hooks/witness-local.json`
    - `PostToolUse` runs `witness_local.js`; `Stop` runs `witness_stop.js`
    - _Requirements: W8.5_

- [x] 12. Web data layer
  - [x] 12.1 Write tests `web_sends_only_get_and_holds_no_token` and translation tests in `apps/agent-witness/web/tests/data.test.ts` using a fake fetch
    - _Requirements: W9.1, W9.2, W9.3_
  - [x] 12.2 Create the package files (`package.json`, `tsconfig.json`, `next.config.ts`, `vitest.config.ts`) and `src/lib/config.ts`, `client.ts`, `translate.ts`
    - Depend on `@kyrbeis/console-kit`; GET only; no token
    - _Requirements: W9.1, W9.2, W10.4_
  - [x] 12.3 Implement `src/lib/timeline.ts` and `src/lib/detail.ts`
    - Index_Document to sessions to actions at most 8 concurrent; the smallest covering digest for proof and anchor
    - _Requirements: W9.3, W9.4_

- [x] 13. Web components and pages
  - [x] 13.1 Write tests `timeline_loading_state`, `timeline_empty_state`, `timeline_error_state`, `timeline_filled_state`, `detail_shows_history_proof_anchor` and `layout_fits_320px_both_themes` in `apps/agent-witness/web/tests/`
    - Each uses a fake fetch and no network
    - _Requirements: W9.3, W9.4, W9.5, W9.6, W9.7, W9.8, W9.9_
  - [x] 13.2 Implement `Timeline.tsx`, `SessionRow.tsx`, `ActionRow.tsx`, `layout.tsx`, `page.tsx` and `loading.tsx`
    - Show tool, path or "redacted", time and status; console-kit loading, empty and error states
    - _Requirements: W9.3, W9.5, W9.6, W9.7, W9.8_
  - [x] 13.3 Implement `src/app/actions/[id]/page.tsx`
    - RevisionHistory, ProofPath and AnchorBadge for the action's revision
    - _Requirements: W9.4_

- [~] 14. Final checks
  - Not done: no final-check results are recorded. Checks to run, once each: `cargo nextest run --workspace`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --all --check`, `pnpm -r test` and `pnpm -r typecheck`; line counts with no file under `apps/agent-witness/` over 280 lines; `git diff` on the protected paths `skeleton/vectors`, `skeleton/packages/hash`, `skeleton/packages/console-kit` and `.kiro/agents` empty, the only change under `skeleton/` being the `VARS` change in `skeleton/crates/kyrbeis-api/tests/config.rs`; a grep of the changed files for secret-looking values (keys, tokens, passwords, credentialed database URLs, email addresses, personal paths) finding none; the Reviewer agent run on all changes with its findings reported.
  - _Requirements: W10.1, W10.2, W10.3, W10.4, W10.5, W10.8_

## Notes

- Every test is required; no sub-task is optional.
- Honest wording applies in code and docs: tampering is detected without being detected itself only once an anchor is confirmed; it is never prevented.
- Open points in `design.md` (id wording, session cap, wrapper scripts) are treated as accepted as designed; report any departure.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["1.3"] },
    { "id": 3, "tasks": ["2.1", "3.1", "4.1", "5.1", "5.2"] },
    { "id": 4, "tasks": ["2.2", "4.2", "5.3"] },
    { "id": 5, "tasks": ["2.3", "3.2"] },
    { "id": 6, "tasks": ["6.1", "7.1", "8.1"] },
    { "id": 7, "tasks": ["6.2", "7.2"] },
    { "id": 8, "tasks": ["7.3"] },
    { "id": 9, "tasks": ["8.2", "9.1"] },
    { "id": 10, "tasks": ["9.2"] },
    { "id": 11, "tasks": ["9.3"] },
    { "id": 12, "tasks": ["10.1"] },
    { "id": 13, "tasks": ["10.2"] },
    { "id": 14, "tasks": ["11.1", "12.1"] },
    { "id": 15, "tasks": ["11.2", "12.2"] },
    { "id": 16, "tasks": ["11.3", "12.3"] },
    { "id": 17, "tasks": ["11.4", "13.1"] },
    { "id": 18, "tasks": ["13.2"] },
    { "id": 19, "tasks": ["13.3"] }
  ]
}
```
