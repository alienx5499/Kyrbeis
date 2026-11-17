# Implementation Plan: kiro-kit

## Overview

Node ESM scripts and tests under `scripts/` (tests use `node:test`), CommonJS under `.kiro/hooks/scripts/`, plus Kiro files. The only product code touched is the two K3 boundary tests, the `secret_guard.js` export guard, and the generated app that the scaffold test compiles in a temp folder. No new runtime dependency. Order: K8, K3, K1, K2, K6, K5, K7, K4, K9 (optional), Report, Final checks.

Rules for every task:

- Write the test first. Run it once with the narrowest target and record the failing line you saw (the test name and the first assertion or "file not found" line). Then write the code and run the same target again.
- If a run prints nothing, start it once in the background, read its log, and never start a second copy while one runs.
- A property test runs at least 256 cases, prints its seed on failure, keeps the seed in `scripts/regressions/<test>.txt`, and carries `// proves K<n>.<m>` plus `Feature: kiro-kit, Property <n>`.
- Plain words, no em dashes, at most 280 lines per file, no secrets (tokens only as `${VAR}`).
- Do not commit. The user handles commits.
- Keep a running list for the Report: per task what was built, test names with the failing line seen first, hook-fire evidence, workflow result per attack, departures from the design.

## Tasks

- [x] 1. K8 hygiene, spec ids and the `test:scripts` wiring
  - [x] 1.1 Add the `test:scripts` script and a CI step (design departure)
    - Run `pnpm test:scripts` first and record the "missing script" failure.
    - Add `"test:scripts": "node --test scripts/"` to the root `package.json`, and one step running it to the `test` job of `.github/workflows/ci.yml`, leaving every other line unchanged.
    - Run `pnpm test:scripts` once (it may find no test yet) and record the result.
    - _Requirements: K8.7 (scope), Departures_

  - [x] 1.2 Write `scripts/specs-hygiene.test.mjs` and watch it fail
    - Tests: every `.config.kiro` under `.kiro/specs/` has a unique `specId`; each unticked box in a finished spec has exactly one reason line directly under it; the six `.kiroignore` rules exist and the old secret rules (`.env*`, `*.pem`, `*.key`) remain; the fixtures README names a source and a licence per fixture file and has no "to be filled in by the user", no "Status" section and no "How to obtain" section.
    - Property test with at least 256 cases for unique ids. `// proves K8.1`
    - Run once: `node --test scripts/specs-hygiene.test.mjs`. Record the failing lines (the shared ids `e7c5f25b`, `ccf6314a`, `99bef250`).
    - _Requirements: K8.1, K8.2, K8.5, K8.6_

  - [x] 1.3 Write property test for unique spec ids
    - **Property 8: Spec ids are unique**
    - **Validates: Requirements K8.1, K3.1**

  - [x] 1.4 Gather evidence for the five open boxes, then fix hygiene
    - Before any edit, compare `hashing-kernel` 13 and 15, `sandbox-and-deploy` 7, `hardening` 16 and 17 with the repo (code, tests, config, docs) and write one evidence line per box in the running Report list.
    - Tick a box only if the evidence shows it done. A box not done stays unticked with one reason line under it.
    - Give each spec that shares an id a new `crypto.randomUUID()` value; keep the first spec of each shared id unchanged.
    - Rewrite `skeleton/crates/kyrbeis-ots/tests/fixtures/README.md` (source and licence per fixture file) and add the six rules to `.kiroignore`, keeping every secret rule.
    - Touch only spec files, that README and `.kiroignore`. No product code.
    - Run `node --test scripts/specs-hygiene.test.mjs` again until it passes.
    - _Requirements: K8.1, K8.2, K8.3, K8.4, K8.5, K8.6, K8.7_

- [x] 2. K3 bugfix spec for the 2^53 seed
  - [x] 2.1 Probe and write the boundary tests first
    - Search `skeleton/crates/kyrbeis-hash/tests` and `skeleton/packages/hash/tests` for an existing single test that asserts both outcomes. If one exists in a language, reuse it and add no duplicate.
    - Otherwise add Rust `data_integer_boundary_rejects_two_pow_53_and_accepts_one_less` to `skeleton/crates/kyrbeis-hash/tests/rules_numbers.rs` and TS `rejects 2^53 and accepts 2^53 - 1 in one data object` to `skeleton/packages/hash/tests/canonical-errors.test.ts` (inside the `integers: the 2^53 boundary` block). Each carries `// proves HTS-4.2, HTS-4.3`.
    - Run each once, before any other change: the Rust test with the narrow filter (check the test binary name first), and `pnpm -C skeleton/packages/hash test`. Record command, name and result.
    - If 2^53 is accepted or 2^53-1 is rejected, stop, write no spec file, change no product file, and tell the user it is a product bug with the observed result for each value.
    - _Requirements: K3.4, K3.5, K3.6, K3.7_

  - [x] 2.2 Show the new tests can fail, with no product defect
    - Copy each test body to a scratch file outside the repo tree with both values moved by one (2^53 expected accepted, 2^53+1 expected rejected), run it, record the failure, delete the scratch file.
    - Do not weaken an existing assertion and do not stage a defect in product code.
    - _Requirements: K3.6, K3.7_

  - [x] 2.3 Write the spec folder `.kiro/specs/fix-business-create-ledger/`
    - K3 is now a real bug: `invoices business create` fails with `the ledger rejected the request: no_ledger` because `HttpPort` ignored the id returned by `create_ledger`.
    - Files: `.config.kiro` (new UUID that no other spec uses), `bugfix.md`, `design.md`, `tasks.md`. Test first: `business_create_makes_ledger_and_tables` in `skeleton/crates/kyrbeis-api/tests/business_create.rs`, fail, fix `http_port.rs`, pass.
    - Run `validate_spec_format` on each document and fix errors.
    - Re-run `node --test scripts/specs-hygiene.test.mjs`.
    - _Requirements: K3.1, K3.2, K3.3_
  - [x] 2.4 Run the full suites and record results
    - Run `cargo test --workspace`, then `pnpm -r test`, then `pnpm lint`, one at a time. Record each result. If one fails, report the command and its output and do not mark the spec complete.
    - _Requirements: K3.8_

- [x] 3. K1 template kit
  - [x] 3.1 Export guard for `secret_guard.js` (design departure)
    - Write the test first: `require('.kiro/hooks/scripts/secret_guard.js')` exposes `SECRET_PATTERNS`, and running the script as a hook still behaves as before. Run once and record the failure ("SECRET_PATTERNS is undefined").
    - Add `module.exports = { SECRET_PATTERNS }` guarded by `require.main !== module`. Run the existing hook script tests (`pnpm test:hooks`) once.
    - _Requirements: K1.11 (shared pattern list), Departures_

  - [x] 3.2 Write the support tests, then `scripts/support/{scan,hooks,words,frontmatter}.mjs`
    - Tests first in `scripts/kiro-kit.test.mjs` (support part): `findSecrets` returns `{kind, line}` and never the value; `checkHookFile` rejects bad JSON, `version` not `v1`, a hook without `name`, an unknown trigger, a bad `action.type`, a missing script path; `lineCount`; `sharedRun(a, b, 10)`; the flat front matter parser. Run once and record the failure (module not found).
    - Property tests, 256 cases each: planted secret, email, database URL or outside path at any line is found with that line and kind, and the failure message names the file and omits the value (`// proves K1.11`); every hook in `.kiro/hooks` resolves its script paths (`// proves K1.12`).
    - Write the four support modules (under 280 lines each) and run the same file until it passes.
    - _Requirements: K1.11, K1.12, K5.9, K6.5, K4.13_

  - [x] 3.3 Write property tests for the shared checks
    - **Property 5: Hook scripts resolve**
    - **Property 6: Scans name the file and hide the value**
    - **Validates: Requirements K1.11, K1.12, K5.9, K7.9**

  - [x] 3.4 Write the Kit checks, then the Kit files
    - Tests first in `scripts/kiro-kit.test.mjs`: exact top-level entries (`README.md`, `steering/`, `hooks/`, `agents/`); exactly four steering files; the `hashing.md` links resolve; `money.md` points to the repo money rule and has at most 6 lines; `structure.md` and `language.md` at most 300 lines; two hook files only; hook commands use `.kiro/hooks/scripts/` paths and no script copy exists in the Kit; one agent `app-builder` with tools exactly `read`, `write`, `shell`, a write allow for `apps/<name>/**` and a deny for `**`, four `resources`; README at most 40 lines. Run once and record the failure (folder missing).
    - Create `skeleton/kiro-kit/` with those files. The README gives the copy steps, says the Kit assumes the repo root as workspace root, and holds the one line that Context7 sends library names and queries to a third-party service.
    - Run `node --test scripts/kiro-kit.test.mjs` until it passes.
    - _Requirements: K1.1, K1.2, K1.3, K1.4, K1.5, K1.6, K1.7, K1.8, K1.9, K1.10, K1.12, K7.7_

- [x] 4. K2 scaffold hook and script
  - [x] 4.1 Write `scripts/scaffold-app.test.mjs` first and watch it fail
    - Temp workspace at `os.tmpdir()/kyrbeis-scaffold-<random>` with copies of the workspace files the script needs.
    - Tests: `refuses_existing_app_and_writes_nothing`, `refuses_bad_name_and_writes_nothing`, `refuses_path_escape_and_writes_nothing` (dot-dot, absolute, symlink); each asserts a non-zero exit code and an unchanged tree hash. Also `first_run_creates_layout_and_edits_two_workspace_lines`, `generated_layout_matches_reference_apps` (core is contained in the generated list, and the generated list sits inside the union; record both lists), the web template has only GET calls, and `generated_app_compiles` (120 s limit, own test).
    - Property tests, 256 cases each, small seeded generator in the test file: refusals write nothing (`// proves K2.8`); `checkName` equals an independent predicate over strings of 0 to 80 characters (`// proves K2.9`); a success adds one line to each workspace file and a second run refuses (`// proves K2.7`); the Kit copy is byte identical (`// proves K2.6`).
    - Run once: `node --test scripts/scaffold-app.test.mjs`. Record the failing line (script not found).
    - _Requirements: K2.6, K2.7, K2.8, K2.9, K2.10, K2.11, K2.12_

  - [x] 4.2 Implement the scaffold script and its modules
    - Create `scripts/scaffold-app.mjs`, `scripts/scaffold/{validate,plan,workspace,apply}.mjs` and the `scripts/scaffold/templates/**` `.tmpl` files, each file under 280 lines.
    - Every check runs before `apply.mjs` writes. Errors print one line, cause first, no stack trace. The Kit copy lands in `apps/<name>/.kiro-kit/`. Next steps are printed and the exit code is 0.
    - Templates follow `apps/agent-witness/crates/witness` and `apps/agent-witness/web` (crate: domain, application, adapters, port trait, one binary as composition root, `tests/main.rs`; web: read-only, translation layer, no ledger writes).
    - Run `node --test scripts/scaffold-app.test.mjs` until it passes. If the compile test passes in 120 seconds or less, keep it on; if not, apply K2.13: move it behind `SCAFFOLD_COMPILE=1`, run `cargo check` and the typecheck by hand once on a generated app, and put the output in the Report.
    - _Requirements: K2.4, K2.5, K2.6, K2.7, K2.8, K2.9, K2.10, K2.12, K2.13_

  - [x] 4.3 Write property tests for the scaffold
    - **Property 1: Refusals write nothing**
    - **Property 2: Name check equals the rule**
    - **Property 3: Success adds the app once and a second run refuses**
    - **Property 4: Kit copy is byte-identical**
    - **Validates: Requirements K2.6, K2.7, K2.8, K2.9, K2.10, K1.7**

  - [x] 4.4 Write the hook tests, then the Scaffold_Hook, name script and steering file
    - Tests first (in `scripts/hooks-config.test.mjs`, new file): `.kiro/hooks/scaffold-app.json` is `PostFileCreate` with matcher `(^|/)apps/[^/]+/APP\.md$` that matches `apps/x/APP.md` and `/abs/apps/x/APP.md` and rejects `apps/x/y/APP.md` and `apps/x/APP.md.bak`; `scripts/scaffold/name-from-path.mjs` prints the segment after `apps/` from stdin JSON by scanning all string values; `.kiro/steering/scaffold-app.md` has `inclusion: manual` and one command line taking `<name>`. Run once and record the failure.
    - Create the hook, `name-from-path.mjs` and the steering file. Run `node --test scripts/hooks-config.test.mjs`.
    - _Requirements: K2.1, K2.2, K2.3_

- [x] 5. K6 project skills
  - [x] 5.1 Write `scripts/skills.test.mjs` first and watch it fail
    - Checks: both `SKILL.md` files exist, at most 300 lines, front matter `name` equals the folder, `description` is 1 to 500 characters with a concrete trigger; each links `.kiro/steering/hashing.md` and shares no run of 10 words with it; the proofs skill names `skeleton/vectors/vectors.json`; the anchor skill lists the lifecycle in order (submitted, pending, confirmed at an anchor height), explains both badges, and has no "ghost", no bare "height", and no "prevents" or "immutable" claim; the referenced paths exist and the failure message names a missing path.
    - Run once: `node --test scripts/skills.test.mjs`. Record the failing line.
    - _Requirements: K6.1, K6.2, K6.3, K6.4, K6.5, K6.6_

  - [x] 5.2 Write the two skills
    - Create `.kiro/skills/rfc6962-proofs/SKILL.md` and `.kiro/skills/opentimestamps/SKILL.md`, with facts read from `skeleton/crates/kyrbeis-ledger` and `skeleton/packages/hash` as they are, and terms from `.kiro/steering/language.md`.
    - Run `node --test scripts/skills.test.mjs` until it passes.
    - _Requirements: K6.1, K6.2, K6.3, K6.4, K6.5_

- [x] 6. K5 Kyrbeis power
  - [x] 6.1 Write `scripts/power.test.mjs` first and watch it fail
    - Checks: `power/` has exactly `plugin.json`, `mcp.json`, `README.md`, `skills/`; `plugin.json` fields limited to the schema set (`$schema`, `name`, `version`, `description`, `author` with `name`, `email`, `url` only, `homepage`, `repository`, `license`, `keywords`, `extensions`), `name` is `kyrbeis` and matches the name pattern, semantic `version`, description 1 to 200 characters, `repository` starts with `https://github.com/`, the six keywords; `mcp.json` has one server `kyrbeis`, `"type": "stdio"`, `command` `kyrbeis-mcp`, `env` with exactly `KYRBEIS_API_URL` and `KYRBEIS_API_TOKEN` as `${...}` text; README at most 40 lines with install, PATH and variable steps in that order; both skills have front matter `name` equal to folder and `description` of 1 to 300 characters with "Use when"; the record skill has numbered steps and states tool name, repo-relative path and hashes, never raw content; the verify skill names all six tools (`record_fact`, `history`, `head`, `verify`, `get_digest`, `prove`) and the words "clean" and "tamper finding"; the secret scan reports file and line.
    - Run once: `node --test scripts/power.test.mjs`. Record the failing line.
    - _Requirements: K5.1, K5.2, K5.3, K5.4, K5.5, K5.6, K5.7, K5.8, K5.9_

  - [x] 6.2 Create the `power/` folder
    - Write `plugin.json` (author name only, no email; owner for `repository` from `git remote`), `mcp.json` (with `$schema`), `README.md`, and the two skills `record-agent-actions` and `verify-history`.
    - Run `node --test scripts/power.test.mjs` until it passes.
    - _Requirements: K5.1, K5.2, K5.3, K5.4, K5.5, K5.6, K5.7, K5.8, K5.9_

- [x] 7. K7 hooks, MCP and steering includes
  - [x] 7.1 Write `.kiro/hooks/scripts/tests/tests_after_task.test.js` first and watch it fail
    - The test runs the script in a temp git repo with a `cargo` shim earlier on `PATH` that records its arguments and environment and exits with a code the test sets. It asserts the path to crate mapping for `skeleton/crates/<name>/` and `apps/*/crates/<name>/`, that other paths map to none, the one line `no crate changed` with exit 0 and no `cargo` call, `PROPTEST_CASES=256` and the `properties` filter, and on a failing shim the line `FAILED: <crate>` with exit 1. It also asserts that no `with_cases(n)` below 256 exists under `skeleton/crates` and `apps`.
    - Property test, 256 cases: for any path list the mapped crates are exactly the distinct crate names. `// proves K7.1`
    - Run once: `node --test .kiro/hooks/scripts/tests/tests_after_task.test.js`. Record the failing line (script not found). Save that output for the Report.
    - _Requirements: K7.1, K7.2, K7.3, K7.4_

  - [x] 7.2 Write `tests_after_task.js` and the `PostTaskExec` hook
    - Create `.kiro/hooks/scripts/tests_after_task.js` (reads `git diff --name-only HEAD` plus untracked files, no stdin) and `.kiro/hooks/tests-after-task.json` (`PostTaskExec`, no matcher, command `node .kiro/hooks/scripts/tests_after_task.js`).
    - Run the same test file until it passes.
    - _Requirements: K7.1, K7.2, K7.3_

  - [x] 7.3 Write property test for the crate mapping
    - **Property 7: Crate mapping**
    - **Validates: Requirements K7.1, K7.2**

  - [x] 7.4 Extend `scripts/hooks-config.test.mjs`, then edit config and steering
    - Tests first: `.kiro/settings/mcp.json` has a `context7` entry `{"url": "https://mcp.context7.com/mcp", "headers": {"Authorization": "Bearer ${CONTEXT7_API_KEY}"}}` and no key value; the `kyrbeis` entry is byte for byte unchanged (compare the parsed object and the original lines from `git show HEAD:`); `.kiro/steering/hashing.md` has the line `#[[file:skeleton/vectors/vectors.json]]`; `.kiro/steering/tech.md` has `#[[file:skeleton/crates/kyrbeis-api/src/routes/table.rs]]`; `tests-on-save.json`, `prompt-capture.json`, `witness.json` use `PostFileSave`, `UserPromptSubmit`, `Stop`; every hook in `.kiro/hooks` passes `checkHookFile`; the new hook uses `PostTaskExec`; the Kit README has the Context7 privacy line. Run once and record the failing lines.
    - Make the edits. If the hooks documentation shows a trigger name that differs from a name in this repo, change the file and record file, old name and new name. Record in the Report that `FileSave`, `PromptSubmit` and `AgentStop` are editor labels.
    - Run `node --test scripts/hooks-config.test.mjs` until it passes.
    - _Requirements: K7.5, K7.6, K7.7, K7.8, K7.9, K7.10_

- [x] 8. K4 tamper-hunt Workflow and the real run
  - [x] 8.1 Write `scripts/tamper-hunt.test.mjs` first and watch it fail
    - Static checks (no Docker): the recipe parses; node types and fields as in the design table (`repeat` with `maxIterations` 3, `onMaxIterations` `abort`, `stopCondition.fileCheck` on `status.json` `$.all_detected`; `parallel` with `joinPolicy` `allSettled` and exactly two branches, Auditor and Reviewer); the five attack names in K4.2 order in both the recipe and `.kiro/agents/tamperer.md`; no `cargo run -p kyrbeis-verification` anywhere; `verify` is called only through the API route or the MCP tool; every step has `modelId` and `effortLevel` with one line of reasoning each; one line saying the Reviewer has no MCP access; evidence passes only through declared `artifacts`; no secret or connection string; `.gitignore` lists `status.json` and `evidence.json`; `last-run.mjs` output has exactly five rows and refuses a connection string or outside path.
    - Preflight test: with `TAMPER_DATABASE_URL` unset or empty, `scripts/tamper-hunt/preflight.mjs` exits non-zero, names the variable, and starts no database client.
    - Run once: `node --test scripts/tamper-hunt.test.mjs`. Record the failing line.
    - _Requirements: K4.1, K4.2, K4.3, K4.5, K4.8, K4.9, K4.10, K4.11, K4.13_

  - [x] 8.2 Fix the Tamperer agent, then write the recipe and scripts
    - Rewrite `.kiro/agents/tamperer.md`: the five attacks in order, shell tool, `verify` by `curl` on the API route with `KYRBEIS_API_URL` and `KYRBEIS_API_TOKEN`, `$TAMPER_DATABASE_URL` kept as literal text and never printed, restore and Clean check after each attack.
    - Create `.kiro/workflows/tamper-hunt.workflow.json` and the folder `.kiro/workflows/tamper-hunt/`; create `scripts/tamper-hunt/{stack.sh,seed.mjs,baseline.sh,preflight.mjs,last-run.mjs}` and add the two `.gitignore` lines (design departure).
    - Read the model id list the running client offers and use only ids it accepts; note any change from the design table in the Report. Run the `validate_workflow` tool and fix until it reports zero errors. If `{{artifacts.evidence}}` is rejected across scopes, name the literal path in the prompt and note it in the Report.
    - Run `node --test scripts/tamper-hunt.test.mjs` until it passes.
    - _Requirements: K4.1, K4.2, K4.3, K4.4, K4.5, K4.6, K4.7, K4.8, K4.9, K4.10, K4.11_

  - [x] 8.3 Start the Throwaway_Stack and save the baseline
    - Needs Docker. Run `scripts/tamper-hunt/stack.sh up` once (random password in shell variables only, nothing written to a file), seed a small ledger, run `baseline.sh save`, and call `verify` on the untouched ledger.
    - If the untouched baseline is not Clean, stop and tell the user, because K4.6 cannot hold.
    - _Requirements: K4.4, K4.6_

  - [x] 8.4 Run the Tamper_Hunt once for real and write `last-run.md`
    - Export `TAMPER_DATABASE_URL` only into the process that runs the workflow. Run the workflow once. Run `last-run.mjs` to write `.kiro/workflows/tamper-hunt/last-run.md` with five rows (attack, what verification reported, pass or fail), and check it holds no connection string and no outside path.
    - If any attack is not detected after the third iteration, stop, tell the user which attack was not detected, leave `last-run.md` as written, and treat it as a product bug.
    - Whatever the outcome, run `stack.sh down` and confirm with `docker ps -a` that project `kyrbeis-tamper` is gone (also on a pass or an error).
    - Record the workflow result for each of the five attacks in the Report.
    - _Requirements: K4.6, K4.7, K4.9, K4.12, K4.13, K4.14, K4.15_

- [ ] 9. K9 headless reviewer in CI (optional)
  Not done: moved to the end of the project, optional.
  - [ ] 9.1 Write the `scripts/ci-config.test.mjs` tests first and watch them fail
    Not done: moved to the end of the project, optional.
    - Tests: a job named `CI_Reviewer` exists and no job lists it under `needs`; its `if` reads the output of `reviewer-key-check`; `permissions` are exactly `contents: read` and `pull-requests: write`; the `--trust-tools` value has no write or shell tool and `--trust-all-tools` is absent; the key appears only as `${{ secrets.KIRO_API_KEY }}` in a step `env`, with no `echo` of it; `timeout-minutes` is 10; the `test` job is unchanged.
    - Run once: `node --test scripts/ci-config.test.mjs`. Record the failing line.
    - _Requirements: K9.3, K9.4, K9.5, K9.6, K9.8, K9.9_

  - [~] 9.2 Add the two jobs to `.github/workflows/ci.yml`
    Not done: moved to the end of the project, optional.
    - Add `reviewer-key-check` (sets output `present`) and `CI_Reviewer` (`needs: reviewer-key-check`, `if` on that output, the two permissions, 10 minute timeout, checkout with `fetch-depth: 0`, install by the curl line from the design, `kiro-cli chat --v3 --no-interactive --agent reviewer --trust-tools=read_file,grep_search`, diff on stdin, one comment through `gh pr comment --edit-last --create-if-none --body-file`).
    - Record the documentation URL (`https://kiro.dev/docs/cli/headless/`) and the date read in the design document.
    - Run `node --test scripts/ci-config.test.mjs` until it passes.
    - _Requirements: K9.1, K9.2, K9.3, K9.4, K9.5, K9.6, K9.7, K9.8, K9.9_

- [x] 10. Checkpoint: stop and send the Report
  - Ensure all tests pass, ask the user if questions arise.
  - Do not commit.

The executor stops after task 10 and sends the Report: per task what was built, the test names with the failing line seen first, hook-fire evidence, the workflow result per attack, and the departures from the design. The executor starts task 11 (Final checks) only when the user agrees.

- [x] 11. Final checks
  - [x] 11.1 Lint and full suites
    - Run `pnpm lint`, then `pnpm test:all` (needs Docker; it starts and removes its own Postgres), then `node --test scripts/`, one at a time. Record each result.
    - _Requirements: K3.8, K1 to K9_

  - [x] 11.2 Fire every new hook once
    - Fire `PostTaskExec` (`tests-after-task`), `tests-on-save`, `prompt-capture`, `witness` and `scaffold-app` once each, one triggering event per hook. For each, record one log line from the hook's own script that shows exactly one firing. The lines hold no secret, no path outside the repo and no `.env*`, `*.pem` or `*.key` path.
    - Open the MCP panel once with `CONTEXT7_API_KEY` set and once without, and record both results.
    - _Requirements: K7.4, K7.5, K7.11, K2.1_

  - [x] 11.3 Check Last_Run, workflow and power
    - Confirm `.kiro/workflows/tamper-hunt/last-run.md` is present with five rows. Run `validate_workflow` again.
    - Validate the `power/` folder against the Agent Plugins format: fetch the live schema `https://agent-plugins.org/schemas/1.0.0/plugin.schema.json` once and compare it with the inline rules in `scripts/power.test.mjs`; record zero errors.
    - _Requirements: K4.1, K4.12, K5.3_

  - [x] 11.4 Line counts and secret grep
    - Count lines of every new or changed file of this feature; none is over 280. Run `scripts/support/scan.mjs` over the repo files of this feature, plus a plain grep for `/Users/`, `postgres://`, `Bearer ` followed by a literal value, and email addresses. Report each hit by file and line, then fix and rotate if a real secret is found.
    - _Requirements: K1.11, K4.13, K5.9_

  - [x] 11.5 Reviewer agent
    - Run the Reviewer agent over all changes of this feature and record each reported violation with its file and line. Fix real violations, then re-run once.
    - _Requirements: K1 to K9_

## Notes

- Tasks marked with `*` are optional. Task 9 is optional as a whole (K9).
- Tests come first in every task. A test that cannot fail is a bug.
- Task 8.4 and task 2.1 contain stop rules for product bugs; follow them and tell the user.
- The executor does not commit.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["1.3", "1.4"] },
    { "id": 3, "tasks": ["2.1"] },
    { "id": 4, "tasks": ["2.2"] },
    { "id": 5, "tasks": ["2.3"] },
    { "id": 6, "tasks": ["2.4"] },
    { "id": 7, "tasks": ["3.1"] },
    { "id": 8, "tasks": ["3.2"] },
    { "id": 9, "tasks": ["3.3", "3.4"] },
    { "id": 10, "tasks": ["4.1"] },
    { "id": 11, "tasks": ["4.2"] },
    { "id": 12, "tasks": ["4.3", "4.4"] },
    { "id": 13, "tasks": ["5.1"] },
    { "id": 14, "tasks": ["5.2"] },
    { "id": 15, "tasks": ["6.1"] },
    { "id": 16, "tasks": ["6.2"] },
    { "id": 17, "tasks": ["7.1"] },
    { "id": 18, "tasks": ["7.2"] },
    { "id": 19, "tasks": ["7.3", "7.4"] },
    { "id": 20, "tasks": ["8.1"] },
    { "id": 21, "tasks": ["8.2"] },
    { "id": 22, "tasks": ["8.3"] },
    { "id": 23, "tasks": ["8.4"] },
    { "id": 24, "tasks": ["9.1"] },
    { "id": 25, "tasks": ["9.2"] },
    { "id": 26, "tasks": ["11.1"] },
    { "id": 27, "tasks": ["11.2"] },
    { "id": 28, "tasks": ["11.3", "11.4"] },
    { "id": 29, "tasks": ["11.5"] }
  ]
}
```
