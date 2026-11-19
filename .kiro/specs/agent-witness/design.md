# Design Document

## Overview

Agent Witness records Kiro tool calls in a Kyrbeis ledger. A hook appends one Line per tool call to `witness.local.jsonl`. On `Stop`, the hook starts `witness replay` in the background. Replay validates each Line, skips Lines the ledger already has, and commits the rest as one session through the public Kyrbeis HTTP API. A Next.js app reads the ledger back with GET requests only.

This document says how. Rules stay in `requirements.md` and are cited by id (W1 to W10). Honest wording applies: Kyrbeis detects tampering without being detected itself only once an anchor is confirmed; it does not prevent it.

### API findings that shape the design

The Kyrbeis API was read for reference only (`kyrbeis-api/src/routes/*`, `requests.rs`, `kyrbeis-mcp/src/client.rs`). Nothing is imported from `skeleton/crates`.

| # | Finding | Effect on the design |
|---|---------|----------------------|
| L1 | A document id must be a lowercase hyphenated UUID (`kyrbeis-hash` check). A 64-hex SHA-256 (W5.2) and the name `index` (W6) are rejected with `bad_request`. | The Ledger_Adapter maps every Witness id to a UUID (see Document ids). **W5.2 and W6 need a wording amendment**: the SHA-256 stays the Witness-side identity, the UUID is derived from its first 16 bytes. |
| L2 | There is no list or query route. Existence is known only from `GET .../documents/{t}/{id}` returning `unknown_document` (404). | Idempotency uses one GET per Line (W5.3). Session discovery uses the Index_Document, which is why W6.4 puts it in the first block. |
| L3 | A write to an existing document needs `expected_version` equal to its current version; a create must omit it. A mismatch returns `version_conflict` (409) and the whole block fails. | Index and session updates read the current revision first. A conflict aborts the block (W6.8); replay may retry once from a fresh read. |
| L4 | The document read returns `canonical`, the stored preimage as JSON; the document body is at `canonical.data`. | The adapter reads state from `canonical.data` and `version`. |
| L5 | Request bodies are limited to 1 MiB (`payload_too_large`). | One session block is capped at 1000 actions (about 400 KB). If more new Lines exist, replay writes consecutive sessions. **This deviates from "exactly one session" in W2.3 and needs a requirements decision.** |
| L6 | Anchors are created by the server's own loops. `POST /ledgers/{l}/digests` issues a digest of the whole journal, even when nothing changed since the last one. | Replay asks for a digest after every second session and after the last, and never when it sent nothing, so a long replay leaves digests at several points in its history. The web app shows whatever digest covers the revision, or the AnchorBadge empty state. |
| L7 | Write routes need `Authorization: Bearer <token>`; reads need none. Errors are `{error, message}`. | The token lives only in the Ledger_Adapter (W7.4, W9.1). |
| L8 | Table names are `[a-z0-9_]{1,63}`; `sessions` and `actions` are valid. Creating an existing table returns `table_exists` (409). | `init` treats `table_exists` as success (W6.2). |

## Architecture

```mermaid
flowchart LR
  H[Hook witness.json] -->|PostToolUse| J[(witness.local.jsonl)]
  H -->|Stop, detached| R[witness replay]
  R --> A[application: replay, init]
  A -->|Port trait| L[Ledger_Adapter HTTP]
  A -->|LineSource trait| F[file adapter]
  L --> K[Kyrbeis API]
  W[Web_App server components] -->|GET only| K
```

Layers follow `structure.md`: `domain` has no IO and no async; `application` depends only on traits (W10.1); adapters depend inward; `main.rs` is the only place adapters are constructed (W10.2). Commands (`init`, `replay`) return an id or an error; the web read path is query-only.

## Components and Interfaces

### Witness crate layout (`apps/agent-witness/crates/witness`)

Every file stays at 280 lines or fewer (W10.4). Package depends on `tokio`, `reqwest`, `serde`, `serde_json`, `sha2`, `uuid`, `proptest` (dev), and no `skeleton/crates` crate (W10.3).

```
src/
  lib.rs                  re-exports modules
  main.rs                 parse args, read env, build adapters, call application (only wiring)
  domain/
    mod.rs
    hash64.rs             Hash64 (W1.2, W1.3)
    at.rs                 UtcSeconds (W1.4, W1.5)
    path.rs               PathField { Repo(String), Redacted }
    action.rs             AgentAction, Status::Recorded (W1.1, W1.6, W1.7)
    session.rs            AgentSession, SessionState, SessionError (W2.1, W2.2)
    line.rs               Line parse and validate -> AgentAction (W1, W3.4)
    ids.rs                line_id = sha256 hex (W5.2); to_uuid; session_uuid; INDEX_UUID
    error.rs              DomainError naming the field
  app/
    mod.rs
    port.rs               trait Port, trait LineSource, PortError
    init.rs               init use case (W6.1, W6.2)
    replay.rs             replay use case and ReplayReport (W5, W2.3, W2.4)
    config.rs             Config { api_url, token, ledger_id } + missing-variable check (W7)
  adapters/
    mod.rs
    http_port.rs          Ledger_Adapter, implements Port (W6.7)
    wire.rs               request/response JSON shapes, error mapping (the only place that knows API terms)
    token.rs              Token newtype, Debug prints [redacted] (W7.4)
    file_source.rs        implements LineSource over a file
    redact_path.rs        redact_path(raw, repo_root) (W4)
tests/
  regressions/            proptest counterexample seeds
```

`redact_path` lives under `adapters` because it reads the file system (W4.4).

### Port and traits

```rust
pub trait Port {
    async fn init(&self) -> Result<LedgerId, PortError>;                  // W6.1, W6.2
    async fn has_action(&self, id: &Uuid) -> Result<bool, PortError>;     // GET action doc
    async fn read_index(&self) -> Result<Option<Index>, PortError>;       // None on 404
    async fn read_session(&self, id: &Uuid) -> Result<Option<SessionDoc>, PortError>;
    async fn commit_session(&self, c: SessionCommit) -> Result<(), PortError>;  // W6.4
    async fn commit_stop(&self, s: StopCommit) -> Result<(), PortError>;        // W6.5
}
pub trait LineSource { fn lines(&self) -> Result<Vec<RawLine>, SourceError>; }
```

Async traits use `async fn` in trait (edition 2024). Command methods return `()` or an id, never data. `read_*` and `has_action` are queries. `PortError` carries `Unreachable`, `Rejected(code)` and `Conflict`; none holds a token or URL.

## Data Models

### Document ids (answers L1)

- `line_id` = lowercase hex SHA-256 of the Line's exact bytes without the trailing newline (W5.2). It is the Witness identity and appears in the report.
- Action document id = UUID from the first 16 bytes of `SHA-256(line bytes)`, formatted lowercase hyphenated. 128 bits make a collision negligible.
- Session document id = UUID from the first 16 bytes of `SHA-256("session\n" + line_id of the first new Line)`. A retried replay of the same batch gets the same session id, so a half-failed run cannot create a second session.
- `INDEX_UUID` is the constant `00000000-0000-0000-0000-000000000001`, standing for the document called "Index_Document".

### Document shapes (the `data` of each revision)

All numbers are integers; no floats (hashing rules).

```
sessions/<session-uuid>:
  { "kind": "session", "state": "started" | "stopped",
    "started_at": "<UTC seconds Z>", "stopped_at": null | "<UTC seconds Z>",
    "actions": ["<action-uuid>", ...] }            // file order (W6.4)
actions/<action-uuid>:
  { "kind": "action", "line_id": "<64 hex>", "tool": "...",
    "path": "<repo-relative>" | null,              // null means Redacted
    "args_hash": "<Hash64>", "result_hash": "<Hash64>",
    "status": "recorded", "at": "<UTC seconds Z>" }
sessions/<INDEX_UUID>:
  { "kind": "index", "sessions": ["<session-uuid>", ...] }   // append order
```

The Index_Document is stored in the `sessions` table, as W6 and the glossary require. Each write sets `actor` to `agent-witness` and `reason` to the verb (`start session`, `stop session`, `record action`). `at` for the ledger revision comes from the server clock, not the request.

### Ledger_Adapter mapping (W6.7)

Auth: `Authorization: Bearer <Api_Token>` on writes only. Base URL path segments are percent-encoded. Request timeout 30 s.

| Port method | Route | Body or note | Success / handled errors |
|-------------|-------|--------------|--------------------------|
| `init` | `POST /ledgers` | `{"name":"agent-witness"}` | 201 `{id}`. A ledger id already in `AGENT_WITNESS_LEDGER_ID` is reused; `init` prints the id and tells the operator to store it in `.env`. |
| `init` | `POST /ledgers/{l}/tables` twice | `{"name":"sessions"}`, `{"name":"actions"}` | 201; `table_exists` 409 counts as success (W6.2) |
| `has_action` | `GET /ledgers/{l}/documents/actions/{uuid}` | none | 200 true; `unknown_document` false |
| `read_index` | `GET .../documents/sessions/{INDEX_UUID}` | version and `canonical.data` | `unknown_document` gives `None` |
| `read_session` | `GET .../documents/sessions/{uuid}` | same | same |
| `commit_session` | `POST /ledgers/{l}/blocks` | `{"writes":[...]}` | 201 `{height}` |
| `commit_stop` | `POST /ledgers/{l}/blocks` | one write | 201 |
| `issue_digest` | `POST /ledgers/{l}/digests` | `{}` | 201 `{id}` |

`init` ordering: create ledger only when `AGENT_WITNESS_LEDGER_ID` is empty. `init` needs only Api_Url and Api_Token; Ledger_Id is read after creation.

Write item shape, exactly as `WriteRequest` deserializes it:

```
{ "table": "actions", "document_id": "<uuid>", "op": "put",
  "data": { ... }, "actor": "agent-witness", "reason": "record action",
  "expected_version": <u64, only when updating> }
```

`commit_session` writes, in this order: each action (create, no `expected_version`), the session (create), and the index (`expected_version` = current index version, or omitted when `read_index` returned `None`). One block, so all or nothing (W6.4, W6.8). `commit_stop` writes the session with `expected_version` = the version read, `state: "stopped"` (W6.5). No `delete` op is ever sent (W6.6).

`wire.rs` maps `{error, message}` bodies: `version_conflict` and `table_exists` become `PortError::Conflict`/success as above; every other code becomes `Rejected(code)`; transport failure becomes `Unreachable`. Messages never include the token (W7.4).

### Hook script design (W8)

`.kiro/hooks/witness.json` (version `v1`) holds two hooks and replaces `witness-local.json`, which is deleted (W8.5):

- `PostToolUse` runs `node .kiro/hooks/scripts/witness_local.js` (append a Line, W8.1).
- `Stop` runs `node .kiro/hooks/scripts/witness_stop.js` (a new small file).

`witness_stop.js`: spawns `cargo run -q -p witness -- replay` (or a built `witness` binary on PATH when present) with `detached: true`, `stdio: "ignore"`, `unref()`, then exits 0 at once (W8.2). Failures are written by a tiny wrapper step: the child runs through `node witness_replay_wrap.js` which waits for the real replay and, on a non-zero exit or spawn error, appends `{"kind":"replay_failed"|"spawn_failed","at":"<UTC seconds Z>"}` to `witness.replay.log`. The wrapper catches its own write errors. No stderr text or environment value is logged (W8.3). Every script body runs in `try/catch` with `process.exit(0)` in all paths (W8.4).

`witness_local.js` keeps its Line fields. Its `resolvePath` is aligned with `redact_path` (W4.5): after the lexical checks it runs `fs.realpathSync` on the path (or its nearest existing parent) and returns `[redacted]` when the real path leaves the real repo root, which closes the symlink gap the current script has. The Line field stays the string `"[redacted]"`; `Line` parsing maps it, and a missing `path`, to `Redacted` (W1.7).

## Replay algorithm (W5, W2)

1. `Config::from_env` checks Api_Url, Api_Token, Ledger_Id; any missing variable gives exit non-zero, one stderr message naming all of them, and no request is sent (W7.3). This runs before the adapter exists.
2. `LineSource` returns raw lines (the file path argument or `witness.local.jsonl`).
3. For each raw line in file order: parse and validate into `AgentAction` (W1). On failure, `invalid += 1`, continue (W5.4).
4. Compute `line_id` and action UUID. `Port::has_action`; if true, `present += 1`, continue (W5.3). Otherwise add to the pending batch.
5. Before step 3 starts, `replay` also looks at the last session in the index: if it is `started` and all its actions exist, `commit_stop` it (W2.4). Session discovery uses `read_index` then `read_session` (answers L2).
6. If the batch is non-empty, split into chunks of at most 1000 (L5). For each chunk: build the session in `started` state, add actions in order (`AgentSession::record`, which returns `SessionStopped` if the state is `stopped`, W2.2), `commit_session`, then stop the session with `commit_stop` (W2.3). `sent += chunk length`.
7. On `Unreachable`, `Rejected` or a read error, stop, print the cause and the report for Lines processed so far, exit non-zero (W5.6). On `Conflict` from the index write, re-read the index once and retry that chunk; a second conflict is an error.
8. Print `ReplayReport { read, sent, present, invalid }` and exit 0 (W5.5).

Why a second replay writes nothing (W5.3): the ids are content-derived, so every previously sent Line hits `has_action` and is counted as present. Re-running after a crash between `commit_session` and `commit_stop` is covered by step 5.

Cost: one GET per Line. That is acceptable for a background job; a larger journal can be handled later by checking only Lines newer than the last session's `started_at`. This is not built now (YAGNI).

## Web app (`apps/agent-witness/web`)

Next.js 16 and TypeScript, package `@kyrbeis/agent-witness-web`, deployed to Vercel. Dependencies: `@kyrbeis/console-kit`, `@kyrbeis/hash` through console-kit, `next`, `react`. Files stay at 280 lines or fewer.

```
web/
  package.json, tsconfig.json, next.config.ts, vitest.config.ts
  src/app/layout.tsx          ThemeScope + global styles (light and dark)
  src/app/page.tsx            timeline (server component)
  src/app/actions/[id]/page.tsx   action detail (server component)
  src/lib/config.ts           reads KYRBEIS_API_URL, AGENT_WITNESS_LEDGER_ID
  src/lib/client.ts           createApiClient(baseUrl, fetchImpl): GET only (W9.1)
  src/lib/translate.ts        translation layer: API JSON -> TimelineSession[], ActionView
  src/lib/timeline.ts         loadTimeline(client): Promise<TimelineResult>
  src/lib/detail.ts           loadAction(client, uuid): history, digest, proof, anchor
  src/components/Timeline.tsx, SessionRow.tsx, ActionRow.tsx
  tests/*.test.tsx
```

- **Data layer**: console-kit `createApiClient` only issues `GET`. The Web_App never sees Api_Token (W9.1). Pages are server components, so no browser CORS dependence and no client-side fetch is needed; `ProofPath` is the only client component and receives data as props.
- **Timeline** (W9.3): `document(l,"sessions",INDEX_UUID)` gives the session list; `unknown_document` means the empty state (W9.6). Each session is read, then each action it names, with at most 8 concurrent requests. Actions show in the session's stored order, which is journal order. `translate.ts` turns `canonical.data` into `{tool, path | "redacted", at, status}`.
- **Detail** (W9.4): `history` feeds `RevisionHistory`. The digest comes from `digests(l)`: pick the smallest digest with `tip_seq >= revision.seq`. Then `inclusionProof(l, seq, digest.id)` feeds `ProofPath` and `anchor(l, digest.id)` feeds `AnchorBadge`. With no covering digest (L6), `AnchorBadge` and `ProofPath` get no anchor/proof and show their own empty states; an anchor `unknown_anchor` 404 is handled the same way.
- **States** (W9.5, W9.7): `loading.tsx` renders console-kit's `LoadingView`; any thrown `ApiError` renders only console-kit's `ErrorView` with no session or action data.
- **Layout** (W9.8): single-column list, `min-width: 0` on rows, long hashes wrapped through console-kit `HexValue`; checked at 320 px in both themes by a style test that asserts no fixed widths over 320 px.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Only one criterion is a universal statement over a large input space. The rest are concrete cases or structure checks (see Testing Strategy).

### Property 1: redact_path never leaks a rooted or traversing path

*For any* generated path string (including empty, `..` segments, leading `/`, backslashes, Unicode, and `.env`, `.pem`, `.key` names) and a repo root, `redact_path` returns either `Redacted` or `Repo(p)` where `p` does not start with `/` and has no `..` segment.

**Validates: Requirements 4.6** (W4.6)

## Error Handling

| Condition | Result | Req |
|-----------|--------|-----|
| Bad `args_hash`, `result_hash` or `at` | `DomainError` naming the field; nothing stored | W1.3, W1.5, W3.4 |
| Action recorded on a stopped session | `SessionError::SessionStopped`; no revision | W2.2 |
| Invalid Line in a replay | counted `invalid`, skipped | W5.4 |
| Missing configuration | exit non-zero, one stderr message naming each variable, no request | W7.3 |
| Unreadable file, unreachable API, `Rejected` code | message with the cause, partial report, non-zero exit | W5.6 |
| `version_conflict` on the index | one retry after re-read, then error; block never partly commits | W6.8, L3 |
| Table already exists | success | W6.2 |
| Web request failure or non-2xx | console-kit `ErrorView` only | W9.7 |
| Hook failure of any kind | exit 0; failure kind appended to `witness.replay.log` when possible | W8.3, W8.4 |

The Api_Token type prints as `[redacted]` in `Debug` and is never in `Display` or error values (W7.4).

## Testing Strategy

Tests are written and run failing before the code they cover (testing rules, W10.8). No test mocks the answer under test: the in-memory `Port` fake implements the real contract (create-only, `expected_version` check, atomic block) so idempotency tests exercise real logic.

**Property test (PBT applies to W4.6 only):** `proptest`, 256 cases, in `tests/redact_path_property.rs`, tag `// proves W4.6` and `Feature: agent-witness, Property 1: redact_path never leaks a rooted or traversing path`. Counterexample seeds go to `tests/regressions/`. Other criteria are examples, integration or smoke tests: they have bounded, concrete behavior or touch the file system, HTTP or Next.js rendering.

**Test list**

| Test | Kind | Req |
|------|------|-----|
| `hash64_rejects_non_lowercase_hex_and_wrong_length`, `at_requires_utc_seconds_z` | example | W1.2 to W1.5 |
| `missing_path_is_redacted`, `status_is_recorded` | example | W1.6, W1.7 |
| `session_only_moves_started_to_stopped`, `action_after_stop_rejected` | example | W2.1, W2.2 |
| `replay_stops_open_session_with_complete_actions` | example | W2.4 |
| `replay_one_session_per_chunk_in_file_order` | example | W2.3, L5 |
| `raw_args_never_stored` | example | W3.3 |
| `invalid_hash_field_rejected_nothing_stored` | example | W3.4 |
| `repo_path_kept_in_clear`, `path_traversal_is_redacted`, `secret_file_names_redacted` | example, temp dir | W4.1 to W4.3 |
| `redact_path_never_rooted_or_traversing` | property, 256 cases | W4.6 |
| `line_id_is_sha256_of_line_bytes`, `uuid_derivation_is_valid_hyphenated_lowercase` | example | W5.2, L1 |
| `replay_local_journal_is_idempotent` | example, fake Port | W5.3 |
| `replay_skips_invalid_lines_and_counts_them` | example, fake Port | W5.4 |
| `replay_prints_report_and_exits_zero`, `replay_error_prints_partial_report` | example | W5.5, W5.6 |
| `init_creates_ledger_and_tables`, `init_treats_existing_table_as_created` | integration, fake HTTP server | W6.1, W6.2 |
| `session_start_block_has_actions_session_and_index`, `stop_writes_new_session_revision` | integration, fake HTTP server | W6.3 to W6.5 |
| `adapter_uses_only_five_routes`, `no_delete_op_sent` | integration | W6.6, W6.7 |
| `commit_failure_leaves_ledger_unchanged` | example, fake Port | W6.8 |
| `replay_without_config_writes_nothing`, `token_never_in_output` | example | W7.3, W7.4 |
| `hook_appends_one_line`, `hook_symlink_outside_repo_redacted`, `hook_matches_redact_path_on_shared_cases` | example, node | W8.1, W4.5 |
| `stop_spawns_detached_and_returns`, `replay_failure_logged`, `hook_always_exits_zero` | example, node | W8.2 to W8.4 |
| `timeline_loading_state`, `timeline_empty_state`, `timeline_error_state`, `timeline_filled_state` | example, fake fetch | W9.3, W9.5 to W9.7, W9.9 |
| `web_sends_only_get_and_holds_no_token`, `detail_shows_history_proof_anchor`, `layout_fits_320px_both_themes` | example | W9.1, W9.4, W9.8 |
| `domain_has_no_io_or_async`, `no_skeleton_crate_dependency`, `adapters_built_only_in_main`, `files_at_most_280_lines` | structure | W10.1 to W10.4 |
| `repo_edits_present` | smoke | W10.5 to W10.7 |

Shared redaction cases (`tests/fixtures/redaction_cases.json`: raw path, expected `Repo|Redacted`) are read by both the Rust and the Node tests, so the hook and `redact_path` cannot drift (W4.5).

## Repo edits (W10.5 to W10.7, W7.2)

- `Cargo.toml`: `members = ["skeleton/crates/*", "apps/agent-witness/crates/*"]`.
- `pnpm-workspace.yaml`: add `"apps/agent-witness/web"`. The existing `"apps/*"` pattern would match only `apps/agent-witness`, which has no package, so the explicit path is needed.
- `.gitignore`: add `witness.replay.log` next to `witness.local.jsonl`.
- `.env.example`: add `AGENT_WITNESS_LEDGER_ID=` (empty).
- `skeleton/crates/kyrbeis-api/tests/config.rs`: add `"AGENT_WITNESS_LEDGER_ID"` to `VARS` and change the array length from 11 to 12. This is the single allowed change under `skeleton/` (W10.5).
- `.kiro/hooks/witness.json` added; `.kiro/hooks/witness-local.json` deleted; `witness_local.js` edited; `witness_stop.js` and `witness_replay_wrap.js` added.
- `.kiro/hooks` and `apps/agent-witness` hold no secret values: configuration is read by variable name only.

## Open points for the requirements

1. **W5.2 and W6 ids (L1):** reword so the SHA-256 is the Line identity and the document id is its UUID form, and name the Index_Document by a fixed UUID.
2. **W2.3 and W6.4 session size (L5):** allow replay to split more than 1000 new Lines into consecutive sessions, or set another cap.
3. **W8.2 wrapper:** the "detached replay" plus W8.3 failure logging needs a small wrapper script, which W8.5 does not list; confirm that adding `witness_stop.js` and `witness_replay_wrap.js` is accepted.
