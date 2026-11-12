# Requirements Document

## Introduction

Agent Witness is the first app built on the Kyrbeis skeleton. It turns each action a Kiro agent takes in this repository into a revision in a ledger, so anyone can later check what the agent did, in what order, and whether the record was rewritten. Kyrbeis detects tampering; it does not prevent it. History is protected only once an anchor is confirmed, and a rewrite is then detectable without the operator's help.

The app stores tool names, repo-relative paths and SHA-256 hashes only. It reaches the ledger only through the public Kyrbeis HTTP API and uses no skeleton crate, to show that any app can be built on the skeleton from outside.

## Glossary

- **Witness**: the Rust crate `apps/agent-witness/crates/witness` (library plus binary `witness`).
- **Web_App**: the Next.js 16 app `apps/agent-witness/web`.
- **Local_Journal**: the gitignored file `witness.local.jsonl` at the repo root, one JSON line per tool call, written by the Hook.
- **Hook**: `.kiro/hooks/witness.json`.
- **Line**: one Local_Journal line with the fields `tool`, optional `path`, `input_sha256`, `output_sha256`, `at`.
- **Hash64**: exactly 64 lowercase hexadecimal characters.
- **PathField**: `Repo(repo-relative string)` or `Redacted`.
- **Port**: the trait through which the application layer reads and writes the ledger.
- **Ledger_Adapter**: the HTTP adapter implementing the Port. It is the only code that knows the Kyrbeis API JSON shapes.
- **Api_Url**, **Api_Token**, **Ledger_Id**: the values of `KYRBEIS_API_URL`, `KYRBEIS_API_TOKEN` and `AGENT_WITNESS_LEDGER_ID`.
- **Index_Document**: the document with the fixed UUID `00000000-0000-0000-0000-000000000001` in the table `sessions`, listing every session id in order.
- **Replay_Report**: the counts of Lines read, sent, already present and invalid.

## Requirements

### W1: Domain types

**User Story:** As a reviewer, I want a small fixed record per action, so that nothing sensitive can be stored.

#### Acceptance Criteria

1. THE Witness SHALL define AgentAction with exactly these fields: tool name, path (PathField), args_hash, result_hash, status and at.
2. THE Witness SHALL accept args_hash and result_hash only as Hash64 values, meaning exactly 64 lowercase hexadecimal characters.
3. IF args_hash or result_hash is not a Hash64 value, THEN THE Witness SHALL reject the AgentAction with an error naming the offending field and SHALL store nothing.
4. THE Witness SHALL accept at only as a UTC time in RFC 3339 form with seconds and a trailing `Z`, for example `2026-10-31T23:59:59Z`, with no fractional seconds and no numeric offset.
5. IF at is not in that form, THEN THE Witness SHALL reject the AgentAction with an error naming the field `at` and SHALL store nothing.
6. THE Witness SHALL define status as `recorded`, because a Line carries no tool outcome.
7. WHEN a Line has no `path`, THE Witness SHALL store the path as `Redacted`.

### W2: Session life cycle

**User Story:** As a reviewer, I want sessions that close, so that the order and end of a run are clear.

#### Acceptance Criteria

1. THE Witness SHALL define AgentSession with exactly two states, started and stopped, and SHALL allow a transition only from started to stopped.
2. IF an action is recorded in a session that is not in the started state, THEN THE Witness SHALL return the named error `SessionStopped` and add no revision to the ledger (test `action_after_stop_rejected`).
3. WHEN `witness replay` finds one or more new Lines, THE Witness SHALL write consecutive sessions of at most 1000 actions each, adding each new Line as one action in file order, and SHALL start and then stop each session, because a request body is limited to 1 MiB.
4. IF `witness replay` finds a session in the started state whose actions are all recorded, THEN THE Witness SHALL stop that session and add no action to it.

### W3: Hashes only

**User Story:** As an owner, I want proof that no raw content is kept, so that the public record leaks nothing.

#### Acceptance Criteria

1. THE Witness SHALL accept tool input and output only as Hash64 values.
2. THE Witness SHALL keep raw tool arguments, raw results and file contents out of the domain, the ledger and the Web_App.
3. WHEN a record is built from a hook payload containing known argument and result text, THE record SHALL contain no substring of that text of 4 or more characters, in any field (test `raw_args_never_stored`).
4. IF a value offered as tool input or output is not a Hash64 value, THEN THE Witness SHALL reject it with an error indicating the invalid field, and SHALL store no record and no part of the value.

### W4: Path redaction

**User Story:** As an owner, I want secret and outside paths hidden, so that the record never names them.

#### Acceptance Criteria

1. WHEN `redact_path(raw, repo_root)` receives a path that resolves inside the repo and does not match `.env*`, `*.pem` or `*.key`, THE Witness SHALL return `Repo(relative)`, where `relative` is the repo-relative path with no leading `/` and no `..` segment (test `repo_path_kept_in_clear`).
2. WHEN `redact_path(raw, repo_root)` receives any of the following, THE Witness SHALL return `Redacted`, with no part of `raw` in the result (tests `path_traversal_is_redacted`, `secret_file_names_redacted`): a path that resolves outside the repo, including by `../` traversal; an absolute path outside the repo; a symlink whose target resolves outside the repo; a path whose file name matches `.env*`, `*.pem` or `*.key`.
3. THE test `path_traversal_is_redacted` SHALL use `../../.ssh/id_ed25519`, an absolute path to a `.env` file outside the repo, and a symlink inside the repo pointing into a temporary home folder outside it, and SHALL assert `Redacted` for each.
4. THE Witness SHALL keep `redact_path` outside the domain, because resolving a symlink reads the file system.
5. WHERE the Hook script and `redact_path` return different results for the same input, THE stricter result (`Redacted` over `Repo`) SHALL apply to both, and THE Hook script SHALL apply the symlink rule in criterion 2.
6. FOR ALL generated path strings, `redact_path` SHALL NOT return a `Repo` value that starts with `/` or contains a `..` segment (256 cases, `// proves W4`).

### W5: Replay

**User Story:** As an operator, I want to send the Local_Journal to the ledger safely more than once.

#### Acceptance Criteria

1. WHEN `witness replay [file]` runs, THE Witness SHALL read the named file, or the Local_Journal if no file is named, and send each Line that passes validation under W1 to the ledger.
2. THE Witness SHALL define the Line identity as the lowercase hexadecimal SHA-256 of the Line's exact bytes, excluding the trailing newline, and SHALL derive the action document id as the lowercase hyphenated UUID formed from the first 16 bytes of that SHA-256, because the Kyrbeis API accepts only UUID document ids.
3. WHEN a Line's document id already exists in the ledger, THE Witness SHALL write nothing for that Line and count it as already present in the Replay_Report, so a second replay of the same file writes zero new revisions (test `replay_local_journal_is_idempotent`, run against an in-memory fake of the Port).
4. IF a Line fails validation under W1, THEN THE Witness SHALL skip it, count it as invalid in the Replay_Report, send nothing for it, and continue with the next Line (test `replay_skips_invalid_lines_and_counts_them`).
5. WHEN a replay ends, THE Witness SHALL print the Replay_Report with the counts of Lines read, sent, already present and invalid, and exit with code 0.
6. IF the file cannot be read or the ledger cannot be reached, THEN THE Witness SHALL print an error naming the cause, print the Replay_Report for the Lines processed so far, and exit with a non-zero code.

### W6: Ledger layout

**User Story:** As a reviewer, I want one clear layout, so that anyone can read the record with the public API.

#### Acceptance Criteria

1. WHEN `witness init` runs, THE Witness SHALL create the ledger `agent-witness` with the tables `sessions` and `actions`, and SHALL print the Ledger_Id.
2. IF a table already exists, THEN `witness init` SHALL treat it as created, SHALL NOT create it again, and SHALL exit with code 0.
3. THE Witness SHALL store each session and each action as a document, and SHALL write through the commit-block route.
4. WHEN a session starts, THE Witness SHALL commit one block holding the session document, the action documents of that session (at most 1000) and a new revision of the Index_Document, and SHALL list the action ids in order in the session document.
5. WHEN a session stops, THE Witness SHALL commit a new revision of the session document.
6. THE Witness SHALL write every document as a new revision and SHALL NOT edit or delete an earlier revision.
7. THE Ledger_Adapter SHALL use only the routes create ledger, create table, commit block and get document.
8. IF the commit-block route returns an error or does not respond, THEN THE Witness SHALL commit no part of the block, SHALL leave the ledger unchanged, and SHALL report the failure to the caller.

### W7: Configuration

**User Story:** As an operator, I want clear failures, so that a missing setting never costs a tool call.

#### Acceptance Criteria

1. THE Witness SHALL read the Api_Url, Api_Token and Ledger_Id from the environment.
2. THE file `.env.example` SHALL list `AGENT_WITNESS_LEDGER_ID=` with an empty value, and the `.env.example` check in `skeleton/crates/kyrbeis-api/tests/config.rs` SHALL expect it.
3. IF the Api_Url, Api_Token or Ledger_Id is unset or empty, THEN `witness replay` SHALL exit with a non-zero code, print a message to standard error naming every missing variable, send no request to the Api_Url, and write no agent action to the ledger (test `replay_without_config_writes_nothing`).
4. THE Witness SHALL keep the Api_Token out of standard output, standard error, log lines and error messages, including when the Api_Token is set and a request to the Api_Url fails.

### W8: Hook

**User Story:** As an agent user, I want recording to stay invisible, so that tool calls are never slowed or blocked.

#### Acceptance Criteria

1. WHEN the `PostToolUse` trigger fires, THE Hook SHALL append exactly one Line to the Local_Journal, with the same Line fields and the same redaction as the version of `witness_local.js` in the repository before this change.
2. WHEN the `Stop` trigger fires, THE Hook SHALL start `witness replay` as a detached background process and exit without waiting for it to finish.
3. IF a background replay exits with a non-zero code or cannot be started, THEN THE Hook SHALL append one entry holding the failure kind and an ISO 8601 UTC timestamp, with no secret values, to the gitignored file `witness.replay.log`.
4. THE Hook SHALL exit with code 0 in every case, including a missing or unwritable Local_Journal, malformed trigger input, and a failure to write `witness.replay.log`.
5. THE Hook file `.kiro/hooks/witness.json` SHALL replace `.kiro/hooks/witness-local.json`, which SHALL be deleted; `witness_local.js` SHALL stay only while the Hook runs it; the new scripts `witness_stop.js` and `witness_replay_wrap.js` SHALL be added under `.kiro/hooks/scripts` and run by the Hook.

### W9: Web timeline

**User Story:** As a reviewer, I want to browse sessions and check one action, so that I need not trust the operator.

#### Acceptance Criteria

1. THE Web_App SHALL send only GET requests and SHALL hold no Api_Token.
2. THE Web_App SHALL read the Api_Url and Ledger_Id from the same variables as the Witness, and SHALL build its components from `@kyrbeis/console-kit`.
3. WHEN the timeline loads, THE Web_App SHALL list every session named by the Index_Document and, for each session, its actions in ascending journal order, showing for each action the tool, the path or the text "redacted", the time and the status.
4. WHEN a reviewer opens an action, THE Web_App SHALL show the RevisionHistory of the action's document, and the ProofPath and AnchorBadge for the action's revision.
5. WHILE the timeline request is pending, THE Web_App SHALL show the loading state.
6. IF the Index_Document names no sessions, THEN THE Web_App SHALL show the empty state.
7. IF a timeline request fails or returns a non-success response, THEN THE Web_App SHALL show only a console-kit error state and no session or action data.
8. THE Web_App SHALL render the timeline without horizontal scrolling at viewport widths from 320 px upward, in both the light and the dark theme.
9. THE Web_App SHALL have the tests `timeline_loading_state`, `timeline_empty_state`, `timeline_error_state` and `timeline_filled_state`, each using a fake fetch and no network.

### W10: Layering, limits and repo changes

**User Story:** As a maintainer, I want the app to follow the skeleton's rules.

#### Acceptance Criteria

1. THE Witness SHALL keep the domain free of I/O and async, keep rules in an application layer that reaches the ledger only through the Port, and keep the Ledger_Adapter as the anti-corruption layer between Agent Witness terms and Kyrbeis API terms.
2. THE Witness SHALL construct every adapter in the `main` function of the binary and in no other function.
3. THE Witness SHALL declare no dependency on any crate located under `skeleton/crates`, in any `Cargo.toml` under `apps/agent-witness/`.
4. THE Witness and the Web_App SHALL keep every source file at 280 lines or fewer.
5. THE feature SHALL change no file under `skeleton/`, except the `.env.example` check named in W7, and SHALL change no file in `skeleton/vectors`, `skeleton/packages/hash`, `skeleton/packages/console-kit` or `.kiro/agents`.
6. THE feature SHALL add `apps/agent-witness/crates/*` to the root `Cargo.toml` workspace members and `apps/agent-witness/web` to `pnpm-workspace.yaml`.
7. THE feature SHALL add the line `witness.replay.log` to `.gitignore`.
8. THE feature SHALL commit each test before the code it covers, and SHALL contain no secret-looking value, meaning no API key, token, password, private key, database URL with credentials, email address or personal file path.
