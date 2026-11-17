# Design Document

## Overview

This design adds files and node tests only. It touches no product code except the two boundary tests of K3. Rules live in `requirements.md`; this file says where each piece goes, how it is built, and what the docs showed on 15 November 2026. Wording is plain, with no em dashes, at most 280 lines per file, and no secrets.

Style for every new script: Node ESM under `scripts/` (tests use `node:test`, no new dependency), CommonJS under `.kiro/hooks/scripts/` to match the existing hook scripts.

## Architecture

```mermaid
flowchart LR
  Hook[PostFileCreate hook] --> Script[scripts/scaffold-app.mjs]
  Steer[/scaffold-app steering/] --> Script
  Script --> Tpl[scripts/scaffold/templates]
  Script --> Kit[skeleton/kiro-kit]
  Script --> WS[Cargo.toml and pnpm-workspace.yaml]
  Tests[scripts/*.test.mjs] --> Support[scripts/support]
  Stack[scripts/tamper-hunt/stack.sh] --> WF[tamper-hunt.workflow.json]
  WF --> Evidence[tamper-hunt/evidence.json]
  Evidence --> Last[last-run.md]
  CI[ci.yml CI_Reviewer] --> Rev[reviewer agent]
```

## Documentation check (read 15 November 2026)

Each item is a result for the design. "Unclear" means the docs do not say, and the choice made is named.

| Item | Result | Source |
| --- | --- | --- |
| Context7 hosted URL (K7.5) | `https://mcp.context7.com/mcp`. Key goes in the header `Authorization: Bearer <key>`. | [Context7 clients](https://context7.com/docs/resources/all-clients) |
| Context7 key through Kiro (K7.5) | Kiro remote servers take `url` and `headers`, and `${VAR}` expands in values, shown with `"Authorization": "Bearer ${API_TOKEN}"`. Entry: `{"url": "https://mcp.context7.com/mcp", "headers": {"Authorization": "Bearer ${CONTEXT7_API_KEY}"}}`. Unclear: whether an unset variable is an error or is sent as the literal text, so the executor opens the MCP panel once with the variable set and once without, and records both. | [Kiro MCP configuration](https://kiro.dev/docs/mcp/configuration/) |
| Headless install (K9) | `curl -fsSL https://cli.kiro.dev/install \| bash`. | [Headless mode](https://kiro.dev/docs/cli/headless/) |
| Headless run (K9) | `kiro-cli chat --v3 --no-interactive --agent <name> --trust-tools=<ids> "<prompt>"`. The docs advise naming `--v3` in every command. The instruction can come from a positional argument or piped stdin, not both. `--trust-all-tools` is not used. For V3 the docs show `--trust-tools=read_file,grep_search`. | same |
| Headless key (K9) | Read from the environment variable `KIRO_API_KEY`. Exit codes are documented on the Exit codes page; the job treats any non-zero code as failed. | same |
| Reviewer agent in CLI (K9) | Agent files may be Markdown or JSON, and the file name becomes the agent name, so `.kiro/agents/reviewer.md` is `--agent reviewer`. Unclear: whether the `name:` field (`Reviewer`) is also accepted, so the job uses the file name. | [Custom agents](https://kiro.dev/docs/custom-agents/creating/) |
| `PostTaskExec` stdin (K7) | The docs list no stdin fields for it. The script reads none and uses `git diff`. | [Hook types](https://kiro.dev/docs/hooks/types/) |
| `PostTaskExec` name (K7), re-read 16 November 2026 | [Hook types](https://kiro.dev/docs/hooks/types/) lists "Post Task Execution" for the IDE and CLI V3 (editor label). The file keeps the PascalCase trigger `PostTaskExec`, as in the other hook files, and no matcher. The page lists no stdin fields, so the script reads none. | same |
| `PostFileCreate` matcher (K2) | For file events the matcher is a regex against the file path. Unclear: whether the path is repo-relative or absolute, and whether the regex is anchored. The pattern is therefore `(^\|/)apps/[^/]+/APP\.md$`, which works for both. | [Hooks](https://kiro.dev/docs/hooks/) |
| `PostFileCreate` name and stdin (K2), re-read 15 November 2026 | [Hook types](https://kiro.dev/docs/hooks/types/) lists "File Create" for the IDE and CLI V3 and gives no stdin fields for it, so `PostFileCreate` stays, as in the table above. The hook command is `node scripts/scaffold-app.mjs "$(node scripts/scaffold/name-from-path.mjs)"`; the substitution inherits the hook's stdin. If no path matches, the name script exits non-zero with no output and the scaffold refuses an empty name. | same |
| Workflow recipe (K4) | File `.kiro/workflows/<name>.workflow.json`. Fields: `name`, `inputs`, `modelId`, `effortLevel`, `steps`. Node types `step`, `sequence`, `repeat`, `parallel`, `watch`. A step needs `id`, `agent`, `prompt` and may set `artifacts`, `modelId`, `effortLevel`. A repeat needs `id`, `steps`, `maxIterations`, `onMaxIterations` (`abort`, `continue`, `pause`) and may set `stopCondition.fileCheck` with `path`, `jsonPath`, `value`. A parallel node needs `id`, `branches`, `joinPolicy` (`all`, `allSettled`, `any`). Artifacts are read as `{{artifacts.<name>}}`. The `validate_workflow` tool checks the file. | [Author workflows](https://kiro.dev/docs/workflows/authoring/) |
| Recipe format choice (K4, task 8.2) | The recipe follows the row above and the contracts of `scripts/tamper-hunt.test.mjs`: every node has `type`, children sit in `steps` or `branches`, artifacts are a map of name to path, as the Kiro docs define. The `validate_workflow` tool is not available to the 8.2 executor, so zero errors is still to be confirmed by a client that has it. Two departures: `stack.sh up` is sourced so the password and token stay in shell variables, and `baseline.sh` runs `psql` inside the throwaway container because the host may have no `psql`. | same |
| Recipe in a sub-folder (K4) | Unclear. The docs say recipes are discovered in `.kiro/workflows/` by suffix and name no sub-folder rule. The recipe stays at `.kiro/workflows/tamper-hunt.workflow.json`; its files go in `.kiro/workflows/tamper-hunt/`. | same |
| Model ids (K4) | The models page lists display names only. The id form `claude-sonnet-4.6` appears in the custom agents page; `claude-haiku-4.5` and `claude-opus-4.6` follow the same form but are not shown by the docs. An unknown id passes validation with a warning and fails mid-run, so the executor reads the id list the client offers before the real run. Effort values seen: `low`, `medium`, `high`, `xhigh`, `max`; an unsupported one falls back to the model default. | [Models](https://kiro.dev/docs/models/), [Effort](https://kiro.dev/docs/models/effort/) |
| `plugin.json` (K5) | Schema 1.0.0 allows exactly: `$schema`, `name`, `version`, `description`, `author` (`name`, `email`, `url` only), `homepage`, `repository`, `license`, `keywords`, `extensions`. Required: `$schema` and `name`. `name` is 1 to 64 characters, lowercase letters, digits, `.` and `-`, no `--` or `..`. Nothing else is allowed. `version` and `description` carry no schema limits, so the K5 limits are enforced by our test. | [Agent Plugins schema](https://agent-plugins.org/schemas/1.0.0/plugin.schema.json), [Create powers](https://kiro.dev/docs/powers/create/) |
| `mcp.json` in a power (K5) | The docs example carries `$schema` (`https://agent-plugins.org/schemas/1.0.0/mcp.schema.json`) and `"type": "stdio"` per server. The power copies that shape. | Create powers |
| Skill front matter (K5, K6) | `name` must equal the folder, lowercase letters, digits and hyphens, at most 64. `description` at most 1024 and says when to use the skill. Optional: `license`, `compatibility`, `metadata`. K5 (300) and K6 (500) are stricter than the docs on purpose. | [Skills](https://kiro.dev/docs/skills/) |

## Components and interfaces

### K1 Kit and shared checks

Files: `skeleton/kiro-kit/{README.md, steering/{hashing,structure,language,money}.md, hooks/{witness,secret-guard}.json, agents/app-builder.md}`.

- Hook commands are the same strings as in `.kiro/hooks/witness.json` and `secret-guard.json` (`node .kiro/hooks/scripts/<file>`). Hooks run from the workspace root, so the Kit suits a workspace whose root is the Kyrbeis repo. `README.md` says so in one line.
- `app-builder.md` uses `tools: [read, write, shell]`, a `fs_write` allow rule for `apps/<name>/**` and a deny rule for `**`, and `resources` of four `file://apps/<name>/.kiro/steering/<file>.md` entries. `<name>` is a visible placeholder; the README step says to replace it. The scaffold copies the Kit byte for byte (K2.6) and does not substitute.
- `scripts/support/scan.mjs`: `walk(dir)`, `findSecrets(text)` returning `{kind, line}`, `lineCount(file)`. It reuses the pattern list of `.kiro/hooks/scripts/secret_guard.js` if that file exports it; the file does not export it today (`SECRET_PATTERNS` is a plain constant), so the design adds `module.exports = { SECRET_PATTERNS }` guarded by `require.main !== module`, and a test that the hook still runs as before. Extra patterns for email, `/Users/`, `/home/` and `postgres://` live in `scan.mjs`.
- `scripts/support/hooks.mjs`: `checkHookFile(path)` returns errors for: not valid JSON, `version` not `v1`, a hook without `name`, `trigger` not in the documented list, `action.type` not `command` or `agent`, a command whose first `.kiro/hooks/scripts/...` path does not exist.
- `scripts/kiro-kit.test.mjs` (K1, K7.9, K7.10): entry lists are exact, steering file lines at most 300, README at most 40 lines, links in `hashing.md` resolve, `money.md` has no sentence longer than the pointer (checked as: at most 6 lines), `app-builder` fields, no script copies in `hooks/`, secret scan names the file, `checkHookFile` on Kit and repo hooks.

### K2 Scaffold

Hook `.kiro/hooks/scaffold-app.json`: `PostFileCreate`, matcher `(^|/)apps/[^/]+/APP\.md$`, command `node scripts/scaffold-app.mjs "$(node scripts/scaffold/name-from-path.mjs)"`. Because the stdin fields of this trigger are only documented as "the file path", `name-from-path.mjs` reads stdin JSON, takes the first string value that matches the matcher, and prints the segment after `apps/`. Unclear which JSON key holds the path, so the script scans all string values. Steering `.kiro/steering/scaffold-app.md` has `inclusion: manual` and one command line with the name argument (the slash command `/scaffold-app`).

File split (all under 280 lines):

| File | Job |
| --- | --- |
| `scripts/scaffold-app.mjs` | read argument, call the steps, print next steps, set exit code |
| `scripts/scaffold/validate.mjs` | `checkName(name)`, `checkTarget(root, name)` (inside `apps/`, no `..`, not absolute, `realpath` of every existing parent stays under `apps/`, existing `apps/<name>/` holds only `APP.md`) |
| `scripts/scaffold/plan.mjs` | builds the full list `{path, bytes}` in memory from templates and the Kit; touches no disk |
| `scripts/scaffold/workspace.mjs` | `addMember(cargoText, name)`, `addPackage(yamlText, name)`: one inserted line each, pure string functions |
| `scripts/scaffold/apply.mjs` | writes the plan; runs only after every check passed |
| `scripts/scaffold/templates/**` | files ending `.tmpl`, with `{{name}}` and `{{Name}}` |

Templates end in `.tmpl` so Cargo, pnpm and Biome ignore them. The crate template follows the layout of `apps/agent-witness/crates/witness`: `Cargo.toml`, `src/{lib,main,domain,app,adapters}.rs`, `src/app/port.rs` (trait), `src/adapters/http_port.rs`, `tests/main.rs`. The web template follows `apps/agent-witness/web`: `package.json`, `tsconfig.json`, `next.config.ts`, `src/lib/{translate,client,config}.ts`, `src/app/{layout,page}.tsx`. The web client has only GET calls (checked by a test that greps the template for `method:` other than GET).

Layout rule for K2.4, K2.5, K2.11: take the file lists of both Reference_Apps, replace `witness` and `invoices` with `<name>`, call the intersection the core and the union the allowed set. The generated list must contain the core and sit inside the allowed set. The executor records both lists in the Report. This reads "matches file by file" as "same relative paths where both references agree".

Workspace edits: Cargo gets `"apps/<name>/crates/*"` appended inside `members`; pnpm gets `  - "apps/<name>/web"` after the last `apps/` line. The `apps/*` glob already in `pnpm-workspace.yaml` is left alone.

Test file `scripts/scaffold-app.test.mjs` is written first. Temp workspace: `os.tmpdir()/kyrbeis-scaffold-<random>` holding copies of `Cargo.toml`, `Cargo.lock`, `pnpm-workspace.yaml`, `skeleton/crates`, `skeleton/kiro-kit`, `skeleton/vectors` and an `apps/` folder with the new `APP.md`. Tests:

- `refuses_existing_app_and_writes_nothing`, `refuses_bad_name_...`, `refuses_path_escape_...` (dot-dot, absolute, symlink): each hashes the tree before and after.
- `first_run_creates_layout_and_edits_two_workspace_lines`.
- `generated_layout_matches_reference_apps`.
- `generated_app_compiles` (own test, 120 s limit): `cargo check -p <name>` with a trimmed `Cargo.toml` (its own `[workspace]`, members `skeleton/crates/*` and the new crate) and `CARGO_TARGET_DIR` set to the repo `target/scaffold-check` to reuse the build cache; the web typecheck runs the reference app's `tsc --noEmit` with `apps/<name>/web/node_modules` symlinked to the reference app's. If either exceeds 120 s, K2.13 applies: the test is moved behind `SCAFFOLD_COMPILE=1` and the Report shows the manual pass.

### K3 Bugfix spec

Folder `.kiro/specs/fix-business-create-ledger/` with `.config.kiro` (new random UUID), `bugfix.md`, `design.md`, `tasks.md`. Probe order: write the two new tests first, run them, then write `bugfix.md` from the observed result.

| Language | File | Test name |
| --- | --- | --- |
| Rust | `skeleton/crates/kyrbeis-hash/tests/rules_numbers.rs` | `data_integer_boundary_rejects_two_pow_53_and_accepts_one_less` |
| TypeScript | `skeleton/packages/hash/tests/canonical-errors.test.ts`, inside the `integers: the 2^53 boundary` block | `rejects 2^53 and accepts 2^53 - 1 in one data object` |

Today `rules_numbers.rs` has `integer_at_2_53_rejected` and `integer_at_2_53_minus_1_accepted` as separate tests, and the TS file has two separate `it` blocks, so no single test asserts both. The new tests assert both outcomes together and carry `// proves HTS-4.2, HTS-4.3` (the hashing-kernel boundary requirements already named in that TS block). Run commands: `cargo test -p kyrbeis-hash --test main data_integer_boundary` (binary name checked by the executor) and `pnpm -C skeleton/packages/hash test`.

K3.6 "can fail" check, with no product defect: copy the test body to a scratch file outside the repo tree with both values moved by one (2^53 expected accepted, 2^53+1 expected rejected), run it, record that it fails, delete it. The cause line in `bugfix.md` is chosen from what the executor sees among: seed in `tests/regressions/properties.txt` while `seed` exists only in `properties_more.rs`; strategy comment in `tests/common/mod.rs` says "0 to 2^53".

### K4 Tamper-hunt

Files: `.kiro/workflows/tamper-hunt.workflow.json`, folder `.kiro/workflows/tamper-hunt/` (`last-run.md` committed; `status.json`, `evidence.json` ignored by git via two lines in `.gitignore`), `scripts/tamper-hunt/{stack.sh, seed.mjs, baseline.sh, preflight.mjs, last-run.mjs}`, `scripts/tamper-hunt.test.mjs`, rewritten `.kiro/agents/tamperer.md`.

Recipe shape (ids unique, finite caps):

| Node | Agent | modelId | effortLevel | Why |
| --- | --- | --- | --- | --- |
| `preflight` step | Tamperer | `claude-haiku-4.5` | `low` | only checks the variable and a Clean baseline |
| `attack-loop` repeat, `maxIterations` 3, `onMaxIterations` `abort`, `stopCondition.fileCheck` on `status.json` `$.all_detected` true | none | none | none | first try plus two retries |
| `attack` step in the loop | Tamperer | `claude-sonnet-4.6` | `medium` | exact SQL and shell work, no deep reasoning |
| `judge` parallel, `joinPolicy` `allSettled` | none | none | none | one branch failing must not hide the other |
| `auditor-verify` branch | Auditor | `claude-sonnet-4.6` | `low` | calls `verify` and copies the result |
| `reviewer-compare` branch | Reviewer | `claude-opus-4.6` | `high` | independent judgment of five claims against evidence |

The `attack` step declares artifacts `evidence` (`.kiro/workflows/tamper-hunt/evidence.json`) and `status`. `reviewer-compare` reads `{{artifacts.evidence}}`. If `validate_workflow` rejects that reference across scopes, the prompt names the literal path instead, and the Report says so. The recipe has one line stating that the Reviewer has no MCP access and checks recorded evidence (K4.8).

Tamperer: edited to the five K4 attacks in K4.2 order, shell tool only, verification by `curl` with a bearer header on `GET /ledgers/<id>/verify` (route in `skeleton/crates/kyrbeis-api/src/routes/verify.rs`), URL and token read from `KYRBEIS_API_URL` and `KYRBEIS_API_TOKEN`. Its text keeps `$TAMPER_DATABASE_URL` as a literal and never prints the value.

Stack driver `stack.sh up|down`, modelled on `scripts/test-all.sh`: project name `kyrbeis-tamper`, random database password from `openssl rand -hex 16` held in shell variables only, `docker compose -f skeleton/docker-compose.yml -p kyrbeis-tamper up -d --wait postgres` (port 5433, tmpfs), then a local `cargo run -q -p kyrbeis-api` with `DATABASE_URL` set to the same URL, a random `KYRBEIS_API_TOKEN`, `KYRBEIS_API_ADDR=127.0.0.1:8787` and `KYRBEIS_MIRROR_DIR` in a temp folder (the API migrates at start, per `compose.rs`). `seed.mjs` writes a small ledger through the API. The owner role of that database is the compose superuser, which is what the append-only triggers in `0001_init.sql` need (`ALTER TABLE ... DISABLE TRIGGER` for the attacks). `TAMPER_DATABASE_URL` is exported only into the process that runs the workflow; it is never written to a file. `down` removes the containers and volumes, stops the API, deletes the temp folder, and exits non-zero if `docker ps -a` still lists project `kyrbeis-tamper`.

Baseline: `baseline.sh save` copies the seven ledger tables (`ledgers`, `tables`, `blocks`, `revisions`, `digests`, `outbox`, `anchors`) into schema `tamper_baseline`; `restore` truncates and refills them from it with triggers disabled. The Tamperer calls `restore` after each attack and then `verify`, which must be Clean. If the untouched baseline is not Clean (for example pending anchors count as findings), the executor stops and reports it, since K4.6 cannot hold.

`last-run.mjs` turns `evidence.json` into `last-run.md` with five rows (attack, what verification reported, pass or fail) and refuses to write if `scan.mjs` finds a connection string or an outside path.

`scripts/tamper-hunt.test.mjs` (static, no Docker): recipe parses; node types and fields as in the table above; five attack names in order in both recipe and `tamperer.md`; no `cargo run -p kyrbeis-verification`; every step has `modelId` and `effortLevel`; no secret pattern; `last-run.mjs` output has exactly five rows. A unit test for K4.5 runs `stack.sh`-independent preflight logic through `tamper-hunt/preflight.mjs` (exit non-zero, message names `TAMPER_DATABASE_URL`, no psql started).

### K5 Power and K6 skills

`power/plugin.json`: `$schema`, `name` `kyrbeis`, `version` `0.1.0`, a description under 200 characters, `author` `{ "name": "Kyrbeis" }` (no email, per K5.9), `homepage`, `repository` `https://github.com/<owner>/Kyrbeis` (the executor fills the real owner from `git remote`, which is not a secret), `license`, and the six keywords of K5.2. `power/mcp.json`: `$schema`, one server `kyrbeis`, `"type": "stdio"`, `command` `kyrbeis-mcp`, two `env` entries. Skills under `power/skills/{record-agent-actions,verify-history}/SKILL.md`.

Project skills: `.kiro/skills/{rfc6962-proofs,opentimestamps}/SKILL.md`, each with a "Use when" description, a link to `.kiro/steering/hashing.md`, and facts taken from `skeleton/crates/kyrbeis-ledger` and `skeleton/packages/hash` as they are.

Tests: `scripts/power.test.mjs` checks every K5 criterion, including the schema rules from the table above (allowed field set, name pattern, author keys) written inline so the test needs no network; in Final checks the executor also fetches the live schema once and compares. `scripts/skills.test.mjs` checks K6 and the K5.8 front matter with a small parser in `scripts/support/frontmatter.mjs` (flat `key: value` lines only). The 10-word overlap rule uses `sharedRun(a, b, 10)` in `scripts/support/words.mjs`, which lowercases and splits on whitespace.

### K7 Hooks and MCP

- `.kiro/hooks/tests-after-task.json`: `PostTaskExec`, no matcher, command `node .kiro/hooks/scripts/tests_after_task.js`.
- `.kiro/hooks/scripts/tests_after_task.js`: lists `git diff --name-only HEAD` plus `git ls-files --others --exclude-standard`, maps each path with `^(skeleton/crates|apps/[^/]+/crates)/([^/]+)/`, then per crate runs `PROPTEST_CASES=256 cargo test -p <crate> properties`. The filter `properties` matches the modules `properties` and `properties_more`. `PROPTEST_CASES` does not override a config that sets `cases` in code, so the test file also asserts that no `with_cases(n)` below 256 exists under `skeleton/crates` and `apps`. No crate: prints `no crate changed`, exit 0. Failure: prints `FAILED: <crate>`, exit 1.
- Test first: `.kiro/hooks/scripts/tests/tests_after_task.test.js`, picked up by `pnpm test:hooks`. It runs the script in a temp git repo with `cargo` replaced by a shim earlier on `PATH` that records its arguments and exits with a code the test sets. The shim reports facts (arguments, environment); the test asserts the mapping, the one-line message, the exit codes and `PROPTEST_CASES=256`. One real run on a small crate happens in Final checks.
- `.kiro/settings/mcp.json`: add the `context7` entry from the table; the `kyrbeis` entry is not touched. Test compares the parsed `kyrbeis` object and the bytes of its lines before and after. The privacy line goes in `skeleton/kiro-kit/README.md` (counts toward its 40 lines).
- Steering include lines are checked by `scripts/hooks-config.test.mjs`, which also runs `checkHookFile` on every file in `.kiro/hooks`, asserts the three trigger names of K7.9, and checks the new hook uses `PostTaskExec`.

### K8 Hygiene

`scripts/specs-hygiene.test.mjs`: all `.config.kiro` ids unique; every `tasks.md` line starting `- [ ]` that sits in a finished spec is followed by exactly one reason line (a spec is finished when it has no `- [ ]` line outside a reason pair, so the test lists any skipped box and its reason). Evidence for the five open boxes is gathered first, one line each, before any edit (K8.3). New ids come from `crypto.randomUUID()`. The fixtures README and `.kiroignore` are edited by hand; a test asserts the six ignore rules and that the old secret rules remain.

### K9 CI reviewer

`ci.yml` gains two jobs and `test` is not touched:

- `reviewer-key-check`: runs a step that sets output `present` from `[ -n "$KEY" ]` with `KEY: ${{ secrets.KIRO_API_KEY }}`. The `secrets` context is not allowed in a job-level `if`, so a job that must show "skipped" needs this earlier job.
- `CI_Reviewer`: `needs: reviewer-key-check`, `if: needs.reviewer-key-check.outputs.present == 'true'`, `permissions` of `contents: read` and `pull-requests: write`, `timeout-minutes: 10`. Steps: checkout with `fetch-depth: 0`; install with the curl line above; run `kiro-cli chat --v3 --no-interactive --agent reviewer --trust-tools=read_file,grep_search` with the diff as piped stdin, output to a file, `KIRO_API_KEY` set only in that step's `env`; post with `gh pr comment --edit-last --create-if-none --body-file` using `GH_TOKEN: ${{ github.token }}` so there is at most one comment.

`scripts/ci-config.test.mjs` gets tests for K9.3 to K9.6 written first and seen failing: job exists and is not in any `needs`; `if` uses the key check output; permissions are exactly the two lines; tools flag has no `write` or `shell`; the key appears only as `${{ secrets.KIRO_API_KEY }}`; no `echo` of it.

## Data models

| Name | Shape |
| --- | --- |
| Scaffold plan | list of `{ path: string, bytes: Buffer }` plus two workspace edits `{ file, before, after }` |
| Hook check result | list of `{ file, message }` |
| Secret finding | `{ file, line, kind }` (never the matched text) |
| `status.json` | `{ "all_detected": boolean, "iteration": number }` |
| `evidence.json` | `{ "attacks": [ { "name", "sql", "verify_result", "restored_clean": boolean, "detected": boolean } x5 ] }` where `sql` writes the URL as `$TAMPER_DATABASE_URL` |

## Correctness properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

Prework: the refusals, name rule, crate mapping and scans are pure functions over a wide input space. The workflow, power, skills, CI job and live run are fixed text or need Docker, so they use example tests and Final checks. After reflection, "bad name", "path escape" and "existing app" are one property, and the two hook-path checks (Kit and repo) are one.

### Property 1: Refusals write nothing

For any name, target path and existing-app state in which the name is not kebab-case, the path leaves `apps/`, or `apps/<name>/` holds a file other than `APP.md`, the scaffold exits non-zero, prints a message naming the cause, and the hash of the whole temp tree and both workspace files is unchanged.

**Validates: Requirements K2.8, K2.9, K2.10**

### Property 2: Name check equals the rule

For any string of 0 to 80 characters drawn from letters, digits, hyphen, dot, slash and space, `checkName` accepts it exactly when an independent character-by-character predicate accepts it (1 to 64 characters, starts with a lowercase letter, only lowercase letters, digits and single hyphens, no trailing hyphen).

**Validates: Requirements K2.9**

### Property 3: Success adds the app once and a second run refuses

For any valid unused name, one run creates the planned files, adds exactly one line to each workspace file, and exits 0; an immediate second run with the same name refuses and leaves the tree as the first run left it.

**Validates: Requirements K2.7, K2.8**

### Property 4: Kit copy is byte-identical

For any Kit file set, the files in `apps/<name>/.kiro-kit/` equal their sources byte for byte, with the same relative paths and no extra file.

**Validates: Requirements K2.6, K1.7**

### Property 5: Hook scripts resolve

For any hook file in `.kiro/hooks` or `skeleton/kiro-kit/hooks`, every `.kiro/hooks/scripts/...` path in a command names an existing file, and the file passes `checkHookFile`.

**Validates: Requirements K1.12, K7.9**

### Property 6: Scans name the file and hide the value

For any clean text with one planted secret, email, database URL or outside path inserted at any line, `findSecrets` reports that line and kind, and the failure message names the file and does not contain the planted value.

**Validates: Requirements K1.11, K5.9, K4.13**

### Property 7: Crate mapping

For any list of repo-relative paths, the mapped crates are exactly the distinct `<name>` values of paths under `skeleton/crates/<name>/` or `apps/*/crates/<name>/`; paths elsewhere map to none; an empty mapping prints the one-line message and runs no test.

**Validates: Requirements K7.1, K7.2**

### Property 8: Spec ids are unique

For any two different folders under `.kiro/specs/` that hold a `.config.kiro`, their `specId` values differ.

**Validates: Requirements K8.1, K3.1**

## Error handling

- The scaffold prints one line per failure (cause first) and never a stack trace; every check runs before `apply.mjs`, so a failure leaves the tree as it was.
- A hook command that fails prints to stderr and exits non-zero; the scaffold hook never hides a refusal.
- `stack.sh down` runs from a `trap`, so a failed or interrupted run still removes the stack; its exit code reports leftovers (K4.15).
- A missing `TAMPER_DATABASE_URL` stops in `preflight` before any SQL (K4.5). A step that fails the baseline check stops the run and keeps `last-run.md` unchanged (K4.14).
- Scans print file, line and kind only.

## Testing strategy

Tests come first, run once to see them fail, then the code. Property tests above run at least 256 cases with a small seeded generator written in the test file (no new dependency); a failing seed is printed and kept in `scripts/regressions/<test>.txt`. Each property test carries a comment such as `// proves K2.9` and `Feature: kiro-kit, Property 2`.

| Test file | Covers |
| --- | --- |
| `scripts/scaffold-app.test.mjs` | K2, properties 1 to 4 |
| `scripts/kiro-kit.test.mjs` | K1, properties 5 and 6 |
| `scripts/tamper-hunt.test.mjs` | K4 static checks, K4.5 |
| `scripts/power.test.mjs`, `scripts/skills.test.mjs` | K5, K6 |
| `scripts/hooks-config.test.mjs` | K7.6 to K7.10 |
| `.kiro/hooks/scripts/tests/tests_after_task.test.js` | K7.1 to K7.4, property 7 |
| `scripts/specs-hygiene.test.mjs` | K8, property 8 |
| `scripts/ci-config.test.mjs` | K9.3 to K9.6, K9.9 |
| Rust and TS boundary tests | K3.5, K3.6 |

Final checks run the live parts that tests cannot: Docker tamper run, MCP panel with and without `CONTEXT7_API_KEY`, each new hook fired once, `validate_workflow`, the live schema fetch, line counts, the secret grep and the Reviewer agent.

## Departures from the brief

- `scripts/*.test.mjs` are not run by CI or `pnpm test:all` today. The tasks add `"test:scripts": "node --test scripts/"` to `package.json` and one CI step, so the new tests guard the repo. This edits two files outside the K list.
- K9 uses a second small job, `reviewer-key-check`, because job-level `if` cannot read `secrets`.
- `secret_guard.js` gains an export guard so the Kit check can reuse its patterns (property 6 relies on one pattern list).
- "Matches the Reference_Apps file by file" is read as core (shared by both apps) contained in the generated list, and the generated list contained in the union.
- `power/mcp.json` carries `$schema` and `"type": "stdio"` as in the Create powers example.
- `.gitignore` gains two lines for `status.json` and `evidence.json` of the tamper hunt.
- The Kit file checks live in `scripts/kiro-kit-files.test.mjs`, because `scripts/kiro-kit.test.mjs` is 246 lines and would pass 280. The Kit hooks reuse the JSON shape of `.kiro/hooks/witness.json` and `secret-guard.json` (`PostToolUse`, `Stop`, `PreToolUse`), and `app-builder.md` reuses the agent format of `.kiro/agents/implementer.md` (`tools`, `permissions.rules`) plus a `resources` list of `file://` entries.
- The Kit hooks assume the workspace root is the repo root, because the shared scripts are addressed from there.
