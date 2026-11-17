# Requirements Document

## Introduction

Kyrbeis already uses Kiro heavily. This feature makes the less visible parts real and checkable: a template kit that every new app inherits, a scaffold hook, a bugfix spec, a Workflow, a power, project skills, more hooks and MCP servers, repo hygiene, and an optional CI reviewer. Kyrbeis detects tampering; it does not prevent it. Copy says "without being detected" and "once confirmed".

Out of scope: any change to `skeleton/crates`, `apps` or `skeleton/packages`, except the boundary tests of K3 and the generated app that the scaffold test compiles in a temp folder. No new runtime dependency.

Style for every file of this feature: plain words as in `.kiro/steering/writing-style.md`, no em dashes, at most 280 lines per file, no secrets (tokens come from the environment only).

### What the repo and the Kiro docs showed

These facts were read before writing. Later phases build on them.

| Topic | Finding |
| --- | --- |
| Hook trigger names | The documented JSON names are `PostFileSave`, `UserPromptSubmit`, `Stop`, `PostTaskExec`, `PostFileCreate`. `FileSave`, `PromptSubmit` and `AgentStop` are the editor labels ("File Save", "Prompt Submit", "Agent Stop"), and `PostTaskExecution` is the old `.kiro.hook` name. The current hooks already use the documented JSON names. |
| Manual hooks | Kiro IDE 1.x cannot create a Manual hook. The docs advise a manually included steering file, which runs as a `/<name>` slash command. K2 therefore uses `PostFileCreate`. |
| `PostTaskExec` input | The docs do not list its stdin fields. K7 finds the touched crate from `git diff --name-only`. |
| Workflow recipe | A file `.kiro/workflows/<name>.workflow.json` with `steps`, node types `step`, `sequence`, `repeat`, `parallel`, `watch`, and per-step `modelId` and `effortLevel`. The docs do not say whether a recipe inside a sub-folder is found, so the recipe sits beside its folder. |
| Power format | Agent Plugins 1.0.0: `plugin.json` (`name`, `version`, `description`, `author`, `keywords`), optional `mcp.json`, `skills/<name>/SKILL.md`. The manifest field is `keywords`; there is no field called "activation keywords". |
| Skill format | `SKILL.md` with `name` (same as folder, lowercase and hyphens, at most 64 characters) and `description` (at most 1024 characters, says when to use the skill). |
| MCP format | `.kiro/settings/mcp.json`; local servers use `command`, `args`, `env`; remote servers use `url`, `headers`; `${VAR}` expands only for approved variables. |
| `kyrbeis-verification` | A library with no binary. The command in `.kiro/agents/tamperer.md` (`cargo run -p kyrbeis-verification -- verify`) does not exist. Verification runs through the API route `verify` or the MCP tool `verify`. |
| `kyrbeis-mcp` tools | `record_fact`, `history`, `head`, `verify`, `get_digest`, `prove`. |
| Sandbox role | `sandbox_tamper` may only `SELECT` and `UPDATE (canonical_bytes)` on `sandbox.revisions` (migration `0003_sandbox.sql`). Delete, reorder, insert and digest attacks need the owner role of the throwaway database. |
| Reviewer agent | It has the `read` tool only and no MCP access, so it cannot call `verify`. |
| Seed 2^53 | The line sits in `tests/regressions/properties.txt` since commit `ca33f77`, the same commit that added the code and tests. No earlier state exists in git. It says `shrinks to seed = 9007199254740992`, but only `put_requires_data(seed ...)` in `properties_more.rs` has a `seed` variable and it persists to `properties_more.txt`, so proptest does not replay this line. Current code rejects 2^53 and accepts 2^53-1. The strategy comment in `tests/common/mod.rs` still says "0 to 2^53" while the range ends at 2^53-1. |
| Spec ids | `e7c5f25b-...` is shared by 7 specs, `ccf6314a-...` by 2, `99bef250-...` by 2. The id in the workflow config text for this feature (`99bef250-...`) is already taken, so this spec uses `ae7fc735-213b-4d7e-8861-340858d25adb`. |
| Open boxes | `hashing-kernel` tasks 13 and 15 are `[ ]`; `sandbox-and-deploy` task 7 is `[ ]`; `hardening` task 16 is `[-]` and task 17 is `[~]`. |
| Real paths | `skeleton/vectors/vectors.json` and `skeleton/crates/kyrbeis-api/src/routes/table.rs` both exist at the paths given. |

### Task shape for `tasks.md`

- Tests first, then code, task by task; each task names its K ids.
- The last task is named "Final checks" and holds: `pnpm lint`, `pnpm test:all` with Docker, `node --test scripts/`, every new hook fired once, Last_Run present, Power folder validated against the Agent Plugins format, line counts, a secret grep, and the Reviewer agent.
- The executor stops before Final_Checks, sends the Report (per task: test names, the failing line seen first, departures from the design), and starts Final_Checks only after the user agrees.
- The executor does not commit.

## Glossary

- **Kit**: the folder `skeleton/kiro-kit/`, a minimal `.kiro` folder that a new app inherits.
- **Scaffold_Script**: `scripts/scaffold-app.mjs <name>`.
- **Scaffold_Hook**: the `PostFileCreate` hook that runs the Scaffold_Script.
- **Reference_Apps**: `apps/agent-witness` and `apps/invoice-trail`.
- **Seed_Bug**: the counterexample `9007199254740992` (2^53) in `skeleton/crates/kyrbeis-hash/tests/regressions/properties.txt`.
- **Tamper_Hunt**: the Workflow `.kiro/workflows/tamper-hunt.workflow.json`.
- **Last_Run**: `.kiro/workflows/tamper-hunt/last-run.md`.
- **Throwaway_Stack**: the Postgres of `skeleton/docker-compose.yml` plus a local `kyrbeis-api`, both removed after the run.
- **Power**: the folder `power/` at the repo root, in the Agent Plugins format.
- **Project_Skills**: `.kiro/skills/rfc6962-proofs/` and `.kiro/skills/opentimestamps/`.
- **Final_Checks**: the last task of `tasks.md`, named "Final checks".
- **Report**: the message the executor sends to the user before Final_Checks.
- **CI_Reviewer**: the optional step in `.github/workflows/ci.yml` that runs the Reviewer agent on pull requests.

## Requirements

### K1: Template kit

**User Story:** As a developer starting a new app on the skeleton, I want a ready `.kiro` folder, so that the app follows the Kyrbeis rules from its first commit.

#### Acceptance Criteria

1. THE Kit SHALL contain exactly these top-level entries, laid out as the `.kiro` folder of a workspace: `README.md`, `steering/`, `hooks/` and `agents/`.
2. THE Kit steering SHALL contain exactly four files: `hashing.md`, `structure.md`, `language.md` and `money.md`.
3. THE Kit `hashing.md` SHALL link `skeleton/vectors/vectors.json` and the repo `.kiro/steering/hashing.md` by repo-relative path.
4. THE Kit `money.md` SHALL point to the repo money rule by repo-relative path and SHALL NOT restate the rule.
5. THE Kit `structure.md` and `language.md` SHALL each be written for an app built on the skeleton, and each SHALL be at most 300 lines.
6. THE Kit hooks SHALL contain exactly two hook files: a witness hook and a secret guard hook.
7. THE Kit hook files SHALL run the shared scripts in `.kiro/hooks/scripts/` by repo-relative path, and the Kit SHALL NOT contain a copy of any of those scripts.
8. THE Kit agents SHALL contain exactly one agent, named `app-builder`, whose tools are exactly `read`, `write` and `shell`.
9. THE `app-builder` agent SHALL restrict write access to its own `apps/<name>/` folder, and SHALL list the four Kit steering files in its `resources`.
10. THE Kit `README.md` SHALL give the copy steps in plain words, in at most 40 lines.
11. IF a Kit file contains a secret, an email address, a database URL or a path outside the repo, THEN THE Kit check SHALL fail and SHALL name the file.
12. WHEN the Kit is copied to `<app>/.kiro`, THE Kit hook files SHALL pass the same JSON checks as the hooks in `.kiro/hooks`, and each repo-relative script path in them SHALL resolve to an existing file.

### K2: Scaffold hook

**User Story:** As a developer, I want one command that creates a new app with the reference layout, so that I do not copy files by hand.

#### Acceptance Criteria

1. WHEN a file `apps/<name>/APP.md` is created, THE Scaffold_Hook SHALL run `node scripts/scaffold-app.mjs <name>` once, with `<name>` taken from the path segment directly after `apps/`.
2. THE Scaffold_Hook SHALL be a `PostFileCreate` hook in `.kiro/hooks/` with a path regex matcher that matches only `apps/<name>/APP.md` (exactly one directory level under `apps/`), because Manual hooks cannot be created in the IDE.
3. THE repo SHALL include a manually included steering file `.kiro/steering/scaffold-app.md` that runs the same command as the slash command `/scaffold-app`, taking `<name>` as its single argument.
4. WHEN the Scaffold_Script runs with a valid name, THE Scaffold_Script SHALL create `apps/<name>/crates/<name>/` with `domain`, `application` and `adapters` modules, an HTTP adapter behind a port trait, one binary as the composition root, and an `it` test binary, with the same file paths relative to the app root as the Reference_Apps.
5. WHEN the Scaffold_Script runs with a valid name, THE Scaffold_Script SHALL create a read-only Next.js web app at `apps/<name>/web/` with the same `package.json` scripts, `tsconfig.json` options and translation layer file paths as the Reference_Apps, and with no code that writes to the ledger.
6. WHEN the Scaffold_Script runs with a valid name, THE Scaffold_Script SHALL copy the Kit into `apps/<name>/.kiro-kit/` so that every Kit file is byte-identical to its source.
7. WHEN the Scaffold_Script creates an app, THE Scaffold_Script SHALL add exactly one entry for the crate to the Cargo workspace members and exactly one entry for the web app to `pnpm-workspace.yaml`, leaving all other existing lines unchanged, and SHALL print the next steps and exit with code 0.
8. IF `apps/<name>/` already exists with any file other than `APP.md`, THEN THE Scaffold_Script SHALL exit with a non-zero code, print an error naming the existing app as the reason, and write no file and change no workspace file.
9. IF `<name>` is not kebab-case (1 to 64 characters; lowercase letters, digits and single hyphens; starting with a letter; not ending with a hyphen), THEN THE Scaffold_Script SHALL exit with a non-zero code, print an error naming the invalid name as the reason, and write no file and change no workspace file.
10. IF the resolved target path is outside `apps/` (for example through `..`, an absolute path or a symlink), THEN THE Scaffold_Script SHALL exit with a non-zero code, print an error naming the path escape as the reason, and write no file and change no workspace file.
11. THE test file `scripts/scaffold-app.test.mjs` SHALL be written before the Scaffold_Script, run once to show it fail, and cover the three refusals of 8 to 10 (each asserting a non-zero exit code and an unchanged file tree), a first-run success, and a generated layout whose file list matches the Reference_Apps file by file.
12. THE test SHALL generate an app into a temp copy of the workspace files it needs, then run `cargo check` on the new crate and the TypeScript typecheck on the new web app, and SHALL pass only if both exit with code 0.
13. IF a full compile exceeds 120 seconds in the test, THEN the Report SHALL show a separate manual `cargo check` and typecheck pass for a generated app, and the test SHALL keep the file-by-file layout check.

### K3: Bugfix spec for the 2^53 seed

**User Story:** As a maintainer, I want the 2^53 counterexample explained as a bugfix spec, so that its history and its regression test are on record.

**Decision:** the 2^53 run found no product defect and its boundary tests stay. The folder named below records a real bug found on the way: `invoices business create` failed with `no_ledger`. Criteria 2 and 3 describe the 2^53 run only; the bug record is `bugfix.md` of that folder.

#### Acceptance Criteria

1. THE folder `.kiro/specs/fix-business-create-ledger/` SHALL contain `bugfix.md` with the sections current behaviour, expected behaviour and unchanged behaviour, a `.config.kiro` with a spec id that differs from the spec id in every other `.config.kiro` under `.kiro/specs/`, `design.md` and `tasks.md`.
2. THE `bugfix.md` SHALL state only facts that git history and a test run show: the seed arrived in commit `ca33f77` together with the code, and no earlier state exists. THE `bugfix.md` SHALL record the current behaviour as the observed result of running the seed value 2^53 (9007199254740992) and the value 2^53-1 (9007199254740991) through the product code, and SHALL NOT record an assumed result.
3. WHERE the run shows the product code rejects 2^53 with `IntegerOutOfRange` and accepts 2^53-1, THE `bugfix.md` SHALL record the fix as already in place and SHALL name the cause found, chosen from what the inspection shows (for example an off-by-one in the strategy range, an off-by-one in a comment, or the seed stored in a file that no test replays), and SHALL cite the repo-relative path of the file where the cause was found.
4. IF the run shows the product code accepts 2^53 or rejects 2^53-1, THEN THE executor SHALL stop before writing any spec file or changing any product file, SHALL tell the user that this is a product bug, and SHALL state the observed result for each value.
5. IF no Rust test and no TypeScript test with the same name exists yet that asserts both 2^53 is rejected with `IntegerOutOfRange` and 2^53-1 is accepted, THEN THE repo SHALL gain one Rust test and one TypeScript test, each with its own descriptive name, that assert both outcomes, and each test SHALL include the requirement ID it proves in a comment. IF such a test already exists in a language, THEN THE executor SHALL reuse it, add no duplicate, and name it in `bugfix.md`.
6. WHEN a boundary test is added, THE executor SHALL run that test once before any fix or comment change, SHALL confirm that the test can fail (by checking that the assertion would fail if the boundary moved by 1), and SHALL record the test name, command, pass or fail result and the gap it covers in the Report.
7. THE executor SHALL NOT introduce, restore or stage a defect in product code, and SHALL NOT weaken an existing assertion, to make the spec look real.
8. WHEN the spec files are written, THE executor SHALL run `cargo test --workspace`, `pnpm -r test` and `pnpm lint`, and SHALL record each result in the Report. IF any command fails, THEN THE executor SHALL report the failing command and its failure output and SHALL NOT mark the spec complete.

### K4: Tamper-hunt Workflow

**User Story:** As a judge, I want to see independent agents attack a throwaway ledger and report what verification found, so that detection is shown and not claimed.

#### Acceptance Criteria

1. THE file `.kiro/workflows/tamper-hunt.workflow.json` SHALL be a valid recipe of the documented format, and the `validate_workflow` tool SHALL report zero errors for it.
2. WHEN the Tamper_Hunt starts, THE Tamper_Hunt SHALL run the Tamperer agent against one ledger in the Throwaway_Stack with exactly five attacks in this order: edit a row, delete a row, reorder two rows, insert a fake revision, change a digest.
3. THE file `.kiro/agents/tamperer.md` SHALL list the same five attacks in the same order and SHALL call verification only through the API `verify` route or the MCP `verify` tool, because no verification binary exists.
4. THE Tamper_Hunt SHALL apply the attacks as the owner role of the Throwaway_Stack database, whose URL comes only from the `TAMPER_DATABASE_URL` environment variable, and SHALL NOT connect to any other database.
5. IF `TAMPER_DATABASE_URL` is unset or empty when the Tamper_Hunt starts, THEN THE Tamper_Hunt SHALL apply no attack, stop with an error naming the missing variable, and leave the Throwaway_Stack database unchanged.
6. WHEN an attack has been applied and its `verify` result has been recorded, THE Tamper_Hunt SHALL restore the baseline, and `verify` run after the restore SHALL report Clean (zero tamper findings) before the next attack starts.
7. WHEN the five attacks have finished, THE Tamper_Hunt SHALL run a `parallel` node with `joinPolicy` `allSettled` holding exactly two branches: the Auditor agent calls `verify` and reports its result verbatim; the Reviewer agent re-reads the saved evidence file and compares each claimed result with it, reporting each of the five attacks as matching or not matching.
8. THE Tamper_Hunt SHALL state in one line that the Reviewer agent has no MCP access, so its branch checks the recorded evidence and not the live ledger.
9. THE Tamper_Hunt SHALL wrap the attack step in a `repeat` node with `maxIterations` 3 (the first try and at most two retries) and `onMaxIterations` `abort`, and WHEN a status file shows that all five attacks were detected, THE repeat node SHALL stop before the next iteration.
10. THE Tamper_Hunt SHALL set `modelId` and `effortLevel` on every step, SHALL give one line per step stating why those values were chosen, and SHALL use only model ids that the model list of the running client accepts.
11. THE Tamper_Hunt SHALL pass evidence between steps only through declared `artifacts`, and no prompt or artifact SHALL contain a secret, a connection string or a password.
12. WHEN the Throwaway_Stack is ready, THE executor SHALL run the Tamper_Hunt once for real and write Last_Run with exactly one row per attack (five rows) holding three fields: the attack, what verification reported, and `pass` or `fail`.
13. THE Last_Run SHALL contain no connection string and no path outside the repo.
14. IF any attack is not detected after the third iteration of the `repeat` node, THEN THE executor SHALL stop, tell the user which attack was not detected, and leave the result in Last_Run unchanged, because that is a product bug.
15. WHEN the run ends, whether it passed, failed or stopped on an error, THE executor SHALL remove the Throwaway_Stack and confirm that it no longer exists.

### K5: Kyrbeis power

**User Story:** As a developer in another repo, I want to install Kyrbeis as a power, so that my agent can record and verify history.

#### Acceptance Criteria

1. THE folder `power/` SHALL contain `plugin.json`, `mcp.json`, `README.md` and `skills/`, in the Agent Plugins 1.0.0 layout, and SHALL contain no other top-level entries.
2. THE `plugin.json` SHALL be valid JSON and SHALL set `$schema`, `name` equal to `kyrbeis`, `version` as a semantic version string (MAJOR.MINOR.PATCH), `description` of 1 to 200 characters, `author`, `license`, `repository` as an `https://github.com/` URL, and `keywords` including "audit trail", "tamper-evident", "append-only ledger", "QLDB", "verify history" and "agent actions".
3. THE `plugin.json` SHALL validate with zero errors against the Agent Plugins 1.0.0 schema and SHALL contain no field that the schema does not permit.
4. THE `mcp.json` SHALL be valid JSON and SHALL define exactly one server, `kyrbeis`, with `command` equal to `kyrbeis-mcp` and an `env` object holding exactly two entries: `KYRBEIS_API_URL` set to `${KYRBEIS_API_URL}` and `KYRBEIS_API_TOKEN` set to `${KYRBEIS_API_TOKEN}`.
5. THE `power/README.md` SHALL be at most 40 lines and SHALL give, in order, the install steps from the GitHub repository URL, the steps to put `kyrbeis-mcp` on the `PATH`, and the names of the two environment variables to set.
6. THE skill `skills/record-agent-actions/SKILL.md` SHALL explain, as numbered steps, how to wire the witness hook into any repo, and SHALL state that an agent action is stored as tool name, repo-relative path and hashes, never raw content.
7. THE skill `skills/verify-history/SKILL.md` SHALL explain how to check a document or an agent session with the six MCP tools, naming each of the six tools, and SHALL explain how to read the verdict, using the words "clean" and "tamper finding" as defined in the project vocabulary.
8. EACH skill `SKILL.md` SHALL have front matter in which `name` equals its folder name and `description` is 1 to 300 characters and contains a "Use when" clause stating the situation in which the skill applies.
9. IF any file under `power/` contains an API key, token value, password, database URL, email address, or an absolute path outside the repository (such as one starting with `/Users/` or `/home/`), THEN THE check for K5 SHALL fail and report the file path and line number.

### K6: Project skills

**User Story:** As an agent working on Kyrbeis, I want proof and anchor knowledge on demand, so that I follow the real rules and do not invent crypto.

#### Acceptance Criteria

1. THE file `.kiro/skills/rfc6962-proofs/SKILL.md` SHALL explain inclusion proofs and consistency proofs as `kyrbeis-ledger` and `@kyrbeis/hash` implement them, SHALL name `skeleton/vectors/vectors.json` as the reference for expected values, and SHALL be 300 lines or fewer.
2. THE file `.kiro/skills/opentimestamps/SKILL.md` SHALL describe the anchor lifecycle in this order: digest submitted to the public calendars, anchor pending, anchor confirmed at an anchor height, and SHALL state what the "pending" badge and the "confirmed" badge each mean, without claiming prevention or absolute immutability, and SHALL be 300 lines or fewer.
3. THE file `.kiro/skills/opentimestamps/SKILL.md` SHALL use only the terms defined in `.kiro/steering/language.md` (including Anchor, Anchor height, Digest, Tip, Protection window, Verification) and SHALL NOT use "ghost" or use "height" without saying whether it is a ledger height or an anchor height.
4. THE `description` field in the front matter of EACH skill file SHALL state at least one concrete trigger for activation (for example, editing or reviewing proof code, or working on anchor status), and SHALL be 500 characters or fewer.
5. THE body of EACH skill file SHALL contain a link to `.kiro/steering/hashing.md` as the source of the hashing rules, and SHALL contain none of that file's rule text copied verbatim (no sequence of 10 or more consecutive words shared with `.kiro/steering/hashing.md`).
6. IF `skeleton/vectors/vectors.json` or `.kiro/steering/hashing.md` does not exist at the referenced path, THEN THE skill file SHALL NOT be committed, and the check that detects this SHALL fail with a message naming the missing path.

### K7: More hooks and MCP

**User Story:** As a maintainer, I want tests to follow each finished task and current library docs to be one tool call away, so that errors surface early.

#### Acceptance Criteria

1. WHEN a task finishes, THE `PostTaskExec` hook SHALL read the changed file paths from `git diff --name-only`, map each path under `skeleton/crates/<name>/` or `apps/*/crates/<name>/` to its crate, and run only the property tests of those crates, with at least 256 cases per property test.
2. IF no changed path maps to a crate, THEN THE `PostTaskExec` hook SHALL print exactly one line stating that no crate changed, run no tests, and exit with code 0.
3. IF the property tests of a changed crate fail, THEN THE `PostTaskExec` hook SHALL print the name of the failing crate and exit with a non-zero code.
4. THE `PostTaskExec` script SHALL have a test file written before the script, and the Report SHALL include the output of one run of that test file that fails because the script does not yet exist or does not yet behave as required.
5. THE file `.kiro/settings/mcp.json` SHALL gain a Context7 server entry, and THE entry SHALL pass any API key only as the literal text `${CONTEXT7_API_KEY}` and SHALL contain no key value.
6. THE `.kiro/settings/mcp.json` SHALL keep the existing `kyrbeis` server entry byte-for-byte unchanged.
7. THE Kit `README.md` or a file under `docs/` SHALL contain one line stating that Context7 sends library names and queries to a third-party service.
8. THE file `.kiro/steering/hashing.md` SHALL contain the line `#[[file:skeleton/vectors/vectors.json]]`, and THE file `.kiro/steering/tech.md` SHALL contain the line `#[[file:skeleton/crates/kyrbeis-api/src/routes/table.rs]]`.
9. THE hooks `tests-on-save.json`, `prompt-capture.json` and `witness.json` SHALL keep the JSON trigger names `PostFileSave`, `UserPromptSubmit` and `Stop` respectively, and THE Report SHALL state that `FileSave`, `PromptSubmit` and `AgentStop` are the editor labels for those triggers.
10. IF the IDE documentation shows a trigger name that differs from a name used in a hook file in this repo, THEN THE executor SHALL change that file to the documented name and SHALL record in the Report the file, the old name and the new name.
11. THE Report SHALL show, for each of the four hooks `PostTaskExec`, `tests-on-save`, `prompt-capture` and `witness`, one log or output line produced by the hook's own script, and THE lines SHALL show that the hook fired exactly once for one triggering event, and THE lines SHALL contain no secret, no path outside the repo and no `.env*`, `*.pem` or `*.key` path.

### K8: Hygiene

**User Story:** As a maintainer, I want the specs, boxes and notes to match reality, so that a reader trusts them.

#### Acceptance Criteria

1. THE `.config.kiro` file of each spec under `.kiro/specs/` SHALL hold a spec id that is unique across all specs, and each spec that currently shares an id with another spec SHALL be given a new id that no other spec uses.
2. WHEN a spec is marked finished, THE spec's `tasks.md` SHALL show every box that was done as ticked, and SHALL show every box that was skipped as unticked with exactly one line of text directly under it that gives the reason for skipping.
3. WHEN K8 starts, THE boxes `hashing-kernel` 13 and 15, `sandbox-and-deploy` 7, and `hardening` 16 and 17 SHALL each be compared with the repo contents (code, tests, config and docs) before any edit, and the evidence found SHALL be recorded in one line per box.
4. IF the repo evidence shows that a box listed in criterion 3 is done, THEN THE box SHALL be ticked. IF the repo evidence shows that the box is not done, THEN THE box SHALL stay unticked, and a skipped box SHALL carry the one-line reason from criterion 2.
5. THE file `skeleton/crates/kyrbeis-ots/tests/fixtures/README.md` SHALL state, for each fixture file in that folder, its source and its licence. THE file SHALL NOT contain the text "to be filled in by the user", the "Status" section or the "How to obtain" section.
6. THE file `.kiroignore` SHALL contain one ignore rule for each of `target/`, `node_modules/`, `.next/`, `fixtures/api/`, `witness.local.jsonl` and `witness.replay.log`, and SHALL keep every secret rule it held before the change (for example `.env*`, `*.pem`, `*.key`).
7. THE changes of K8 SHALL modify only spec files under `.kiro/specs/`, `skeleton/crates/kyrbeis-ots/tests/fixtures/README.md` and `.kiroignore`, and SHALL modify no file of product code (Rust sources, TypeScript sources, tests, `Cargo.toml` or `package.json`).

### K9: Headless reviewer in CI (optional)

**User Story:** As a maintainer, I want the Reviewer agent to comment on pull requests, so that steering breaks are caught before merge.

#### Acceptance Criteria

1. WHERE requirements K1 to K8 are complete, THE `.github/workflows/ci.yml` file SHALL contain one job named `CI_Reviewer` that runs the Reviewer agent through the headless Kiro CLI on `pull_request` events.
2. WHEN a pull request is opened, synchronized or reopened, THE CI_Reviewer job SHALL run the Reviewer agent once and post its result as at most 1 comment on that pull request.
3. IF the secret `KIRO_API_KEY` is not set, THEN THE CI_Reviewer job SHALL be skipped with a conclusion of "skipped" and SHALL NOT report a failure.
4. THE CI_Reviewer job SHALL declare `permissions` containing only `contents: read` and `pull-requests: write`, and no other permission.
5. THE CI_Reviewer job SHALL give the Reviewer agent only read-only tools, and SHALL NOT grant it file-write, shell-write or network-write tools.
6. THE CI_Reviewer job SHALL reference the key only as `${{ secrets.KIRO_API_KEY }}`, and SHALL NOT write the key value to the job log, to a file in the repository, or to the pull request comment.
7. THE CI_Reviewer job SHALL use the install steps and CLI flags listed in the Kiro headless documentation as read on the day the design is written, and the design document SHALL record the documentation URL and that date.
8. IF a CI_Reviewer step fails or exceeds 10 minutes, THEN THE CI_Reviewer job SHALL end as failed or cancelled without changing the result of the `test` job, and no job other than CI_Reviewer SHALL list CI_Reviewer under `needs`.
9. THE `scripts/ci-config.test.mjs` file SHALL contain tests that cover criteria 3 to 6, and those tests SHALL be written and seen failing before the CI_Reviewer job is added to `ci.yml`.
