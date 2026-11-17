# Implementation Plan: Hardening

## Overview

Order follows H20.1: Biome, format pass, H16, trust items H2 to H9, H10 and H11, H12, H13 and H14, H15, report, Final checks. Two departures (see Notes): H21 (website polish) sits after H15, and H17 sits after H21.

**Test-first line (H18, applies to every task from 5 onward):** one task covers one test file. Write ALL tests of that file, run the file ONCE and see the new tests FAIL for the stated reasons, record the failing lines in the Task_Report, then write the code, then run the file ONCE and see it pass. **PIN** tests hold on current code (design: H3, H4, H6, H7). In a PIN task the mutation run is the failing-first run: apply each named mutation as its own run, see the named test fail, record that line, revert; then do one passing run. Mutation runs are listed as sub-bullets.

Rules for every task:
- Run only the changed package's tests per task, with the narrowest target (one test file). Do not run the whole workspace in a task.
- Run `pnpm test:all` only at the end of each H group: the last task of a group that touches Rust or the database carries the sub-bullet "H-group checkpoint: run pnpm test:all once". It is not a separate task.
- If a run returns nothing (`-1`, no output), it is a timeout: start it ONCE in the background and read the log. Never launch a second copy while one is running.
- If a permission rule blocks a write, stop and report the path and exact content.
- No secret-looking value in any file. Source files stay at 280 lines or fewer; `skeleton/vectors/vectors.json` (generated data) is exempt.
- Database tests run through `pnpm test:all` once task 3 exists. If Docker is not running, say so and do not mark them checked.

## Tasks

- [x] 1. Add Biome (H1), its own task and commit
  - [x] 1.1 Check `@biomejs/biome@2.6.6` exists on npm; STOP and tell the user if not (Risk 9)
    - Then add it as an exact root dev dependency, add `biome.json` (H1.2, H1.3), scripts `lint`, `format`, `check` (H1.4)
    - Test: `scripts/biome-config.test.mjs` reads `package.json` and `biome.json`; asserts exact version, `$schema` version, `vcs` off, width 100, double quotes, all `files.includes` skips, three scripts, no rule set to `off`
    - Fails first: no `biome.json`, no dependency
    - _Requirements: H1.1, H1.2, H1.3, H1.4, H1.7_
  - [x] 1.2 Add `pnpm lint` to `.github/workflows/ci.yml`; one Biome line each in `tech.md` and `testing.md`
    - Test: extend 1.1 test to assert the CI step and both steering lines
    - Fails first: CI has no lint step, steering has no Biome line
    - _Requirements: H1.5, H1.6_

- [x] 2. One-time format pass (H1), reported separately, own commit
  - [x] 2.1 Run `pnpm check` once over existing code; commit only that result
    - Test: `pnpm lint` before the run
    - Fails first: lint exits non-zero on unformatted files
    - Record the exit code and the count of changed files in the Task_Report
    - _Requirements: H1.8_
  - [x] 2.2 Fix remaining lint errors by hand, no rule switched off
    - A suppression is one `biome-ignore` comment with its reason
    - Test: `pnpm lint` after fixes
    - Fails first: the errors left after 2.1; passes when none remain
    - _Requirements: H1.9_
  - [x] 2.3 Run the existing tests once (`pnpm -r test`, `cargo test --workspace` without DB tests) and see them pass
    - Not a failing-first task: it shows no behaviour changed
    - _Requirements: H1.10_

- [x] 3. Test command with Docker (H16)
  - [x] 3.1 Write `scripts/test-all.test.mjs`, then `scripts/test-all.sh` and root `"test:all"`
    - Test: `script_has_trap_require_db_and_no_password`; greps for `trap`, `KYRBEIS_REQUIRE_DB=1`, `docker info` check, `openssl rand`, no hard-coded password, no `echo` of a password
    - Fails first: script does not exist
    - Change: script per design "H16 design" steps 1 to 5; `package.json` gets `test:all`; `testing.md` gains one line
    - _Requirements: H16.1, H16.2, H16.3, H16.4, H16.5, H16.6_
  - [x] 3.2 Run `pnpm test:all` once; report the result
    - If Docker is not running, report that and leave later DB checks unchecked
    - _Requirements: H16.5, H18.6_

- [x] 4. H2: STOP POINT before any Bundle design
  - [x] 4.1 `tip_seq_must_match_tree_size` (TS, `apps/invoice-trail/verifier/tests`)
    - Fails first: digest with `tip_seq` 4 and `tree_size` 9 passes `readDigest`
    - Change: `readDigest` flags the mismatch with an exact reason
    - _Requirements: H2.1, H2.2_
  - [x] 4.2 STOP. Tell the user per H19.2 and H2.4, using design "Decision needed: H2", and wait for option 1, 2 or 3
    - State: current API cannot bind a Bundle to the newest version offline; options 1 (Bundle claim), 2 (additive head route), 3 (note and 4.1 only)
    - Do not start 4.3 to 4.5 before the answer. If option 3, mark them skipped and keep 4.6
    - _Requirements: H2.4, H19.2_
  - [x] 4.3 After the answer: `truncated_bundle_is_flagged`
    - Fails first: Verifier returns `ok` true for a bundle with the last revision dropped and `current` rewritten
    - _Requirements: H2.1, H2.2, H2.3_
  - [x] 4.4 Implement the chosen option in Verifier and in the web bundle assembly (option 1: `newest_version`, `newest_seq`; old bundles fail with "no newest-version claim")
    - _Requirements: H2.1, H2.2_
  - [x] 4.5 Run `truncated_bundle_is_flagged` once and see it pass
    - _Requirements: H2.3_
  - [x] 4.6 Verifier note states the check covers the newest version as of the Digest only
    - Test: `honest_note_covers_newest_as_of_digest`; fails first: current note lacks that sentence
    - _Requirements: H2.5_

- [x] 5. H3 and H4: proof and Verifier pins
  - [x] 5.1 Hash_Package proof tests (`skeleton/packages/hash/tests`, PIN): `inclusion_rejects_short_path_against_inner_node_root`, `inclusion_rejects_extra_hash_with_recomputed_root`, `consistency_rejects_short_path_against_inner_node_root`
    - Write all three, then the mutation runs below, then one passing run
    - Mutation: delete the final `s === 0` check in `verify.ts`; `inclusion_rejects_short_path_against_inner_node_root` must fail
    - Mutation: remove step 4a; `inclusion_rejects_extra_hash_with_recomputed_root` must fail
    - Mutation: remove the step-7 `s === 0` check; `consistency_rejects_short_path_against_inner_node_root` must fail
    - _Requirements: H3.1, H3.2, H3.3_
  - [x] 5.2 Rust proof property test (`skeleton/crates/kyrbeis-ledger/tests/merkle_properties.rs`, PIN): `consistency_rejects_each_flipped_path_hash_up_to_64` (256 cases, `// proves MRK-5`)
    - **Property 1: Proof verifiers reject a flipped path hash**
    - **Validates: Requirements H3.1, H3.2**
    - Mutation: skip the final size check in the Rust verifier; the test must fail
    - _Requirements: H3.1, H3.2_
  - [x] 5.3 Verifier `check.test.ts` (`apps/invoice-trail/verifier/tests`): one test per check, exact reason text
    - PIN tests: `wrong_document_id_fails_with_reason`, `forged_leaf_hash_matching_tampered_content_fails_on_inclusion`, `stale_leaf_hash_with_valid_proof_fails`, `leaf_index_not_seq_fails`, `proof_tree_size_not_digest_fails`, `seq_beyond_tip_fails`, `equal_seq_twice_fails`, `version_gap_fails`, `current_differs_from_newest_fails`, `wrong_digest_root_fails`, `bundle_error_alone_makes_ok_false`
    - Mutation: remove each check in `check.ts` and `revision.ts` one at a time; the named test fails; revert
    - Mutation: change `<=` to `<` for `equal_seq_twice_fails`; it must fail
    - Property 2: `malformed_bundle_json_shapes_never_throw` (fast-check, 256 runs, includes null, numbers, `__proto__` keys)
    - **Property 2: The Verifier never throws**
    - **Validates: Requirements H4.2**
    - Fails first: a throw on some shape; fix `verifyBundle` to return `ok` false. If none throws, treat as PIN and mutate by removing a guard
    - _Requirements: H4.1, H4.2, H4.3_
  - [x] 5.4 Verifier UI `ui.test.ts` (jsdom): `render_reason_is_text_not_html`, `anchor_confirmed_shows_bitcoin_block`, `anchor_string_shown_verbatim`, `honest_note_requires_block_for_confirmed`, `unreadable_json_shows_message`
    - Fails first for each: name the reason when the run shows it; if one passes, mutate `ui.ts` (for example `textContent` to `innerHTML`) and record that line
    - H-group checkpoint: run pnpm test:all once
    - _Requirements: H4.4, H4.5_

- [x] 6. H5: sandbox limits
  - [x] 6.1 `skeleton/crates/kyrbeis-api/tests/sandbox_ip.rs`: Property 3 with a `trusted` input and an oracle (`// proves` the sandbox requirement)
    - **Property 3: Client address follows the trust setting**
    - **Validates: Requirements H5.1, H5.2**
    - Fails first: `client_ip` takes no `trusted` argument and trusts the header always
    - Change: `Config.trusted_proxy` from `KYRBEIS_TRUSTED_PROXY == "1"`; `HttpConfig`, `AppState` and `client_ip(headers, socket, trusted)`
    - _Requirements: H5.1, H5.2_
  - [x] 6.2 Render config test `scripts/render-config.test.mjs`: `render_sets_trusted_proxy` (text read)
    - Fails first: variable absent from `render.yaml`
    - Change: `render.yaml` sets `KYRBEIS_TRUSTED_PROXY` to `1`; `.env.example` lists the name empty
    - _Requirements: H5.3_
  - [x] 6.3 Body cap test (`kyrbeis-api/tests`): `content_length_over_cap_rejected_before_body_read`: `Content-Length` 1048577, stalled body, 413 within a timeout
    - If it passes at once, it is a missing assertion (design); mutation: remove the header check in `body.rs`, the test must fail (PIN)
    - _Requirements: H5.6_
  - [x] 6.4 Sandbox HTTP test file (`kyrbeis-api/tests/sandbox_http.rs`, memory sandbox, no Postgres): `sandbox_http_rate_limit_without_postgres`, `sandbox_spoofed_client_ip_header_cannot_bypass_limit`, `sandbox_is_not_anchored_after_real_digest_and_anchor_pass`
    - Write all three; the first run fails for the reasons below
    - Fails first: no memory sandbox backend exists (compile error naming it); then the 6th `POST /sandbox` from one address must get 429 `sandbox_rate_limited`; rotating `true-client-ip` must not yield more than 5 sandboxes; for the anchoring test, if it passes, mutate by letting the pass pick sandbox ids
    - Change: add `memory_sandbox.rs` and `MemoryWiring::with_sandbox()` per design "H5 design" (write the memory backend first, then the spoof and no-anchoring cases use it)
    - H-group checkpoint: run pnpm test:all once
    - _Requirements: H5.2, H5.4, H5.5, H5.7_

- [x] 7. H6 and H7: pins
  - [x] 7.1 `skeleton/crates/kyrbeis-api/tests/auth.rs` (PIN): `token_compare_is_constant_time` (source grep with a negative case on an in-memory string)
    - Mutation: replace `ct_eq` with `==` in `auth.rs`; the test must fail
    - _Requirements: H6.1, H6.2_
  - [x] 7.2 `apps/invoice-trail/crates/invoices/tests/money.rs` (PIN): `paisa_parse_rejects_malformed_forms` (all ten forms) and `div_round_half_up_table`
    - Mutation: change `+ den` rounding to `+ den - 1`; the table test must fail
    - Mutation: loosen the parse check; the malformed test must fail
    - _Requirements: H7.1, H7.2_
  - [x] 7.3 Web `inr.test.ts` (PIN): `formatInr_negative_zero_has_no_sign`, `formatInr_strips_leading_zeros`, `formatInr_rejects_malformed`
    - Mutation: loosen the `formatInr` regex; the malformed test must fail
    - H-group checkpoint: run pnpm test:all once
    - _Requirements: H7.3_

- [x] 8. H8: Db tests cannot pass by skipping
  - [x] 8.1 Require-Db helper test (`skeleton/test-support`, run from the `kyrbeis-pg` tests): `pg_tests_fail_when_required_db_missing`
    - Fails first: helper does not exist, skip helpers skip
    - Change: add `skeleton/test-support/require_db.rs`, take `(lookup, names)`, panic when Require_Db_Mode is on and a name is unset; wire it into the three skip helpers and `props_anchor_stale.rs`
    - _Requirements: H8.1_
  - [x] 8.2 Anchoring fixture test (`kyrbeis-anchoring/tests`): `fixtures_must_exist` asserts `pending.ots` and `confirmed.ots`
    - Fails first: the fixture test has no file check; remove a fixture in a scratch run and see it fail
    - Change: CI sets `KYRBEIS_REQUIRE_DB` and both URLs
    - _Requirements: H8.2, H8.3_
  - [x] 8.3 Verification service test (`kyrbeis-verification/tests`): `app_service_each_read_port_failure_returns_error_and_no_report`
    - Fails first: if a port error is swallowed; otherwise PIN with mutation: swallow the journal port error
    - _Requirements: H8.4_
  - [x] 8.4 Digest issue test (`kyrbeis-ledger/tests`): `issue_digest_uses_clock_and_id_generator` with fixed clock and id generator
    - Fails first: if the digest uses another source; otherwise PIN with mutation: call `SystemTime::now()`
    - _Requirements: H8.6_
  - [x] 8.5 `kyrbeis-pg` Db tests (run via `pnpm test:all`): `migrate_twice_changes_nothing`, `read_methods_write_no_row`, `journal_and_digest_store_errors_have_no_sql_or_url`
    - PIN; mutation for each: drop `IF NOT EXISTS`, add a write to `load_tip`, put the SQL in the error text
    - Not checked unless Docker ran them
    - H-group checkpoint: run pnpm test:all once
    - _Requirements: H8.5_

- [x] 9. H9: secrets stay out
  - [x] 9.1 Tracing test (`kyrbeis-api/tests`): `config_secrets_never_in_tracing_output`: 20-line capture subscriber, plus the binary run through `CARGO_BIN_EXE_kyrbeis-api` with fake secrets
    - Fails first: negative case, a scratch `tracing::warn!` with a fake secret is caught
    - _Requirements: H9.1_
  - [x] 9.2 Source scan test (`kyrbeis-api/tests`): `sandbox_secret_url_read_only_in_config_and_compose` (source scan with a negative case)
    - Fails first: a scratch string with the name in another file is flagged
    - _Requirements: H9.2_
  - [x] 9.3 Repo scan test (`scripts/secret-scan.test.mjs`): `no_secret_like_values_in_repo` (scan with a negative case; allowed forms from `security.md`)
    - H-group checkpoint: run pnpm test:all once
    - _Requirements: H9.3_

- [x] 10. H10 and H11: vectors and web contracts
  - [x] 10.1 Vectors guard test (Node, `skeleton/vectors`) and generator block: pin SHA-256 of the existing entries, then add the new vectors (H10.2, one reject per code, `only: "ts"` for `InvalidString`)
    - First step: run the generator and confirm it reproduces the current `vectors.json` byte for byte; if not, append with a one-off script
    - Fails first: guard expects the new entries; they do not exist yet
    - `vectors.json` is generated data and exempt from the line limit
    - _Requirements: H10.1, H10.2, H10.3_
  - [x] 10.2 Rust vectors test (`kyrbeis-hash/tests`): map each `HashError` code to its own name, no `Other`, no `_` arm; Rust counts loaded vectors against the file keys
    - Fails first: today the test uses `Other`; new reject vectors fail until mapped
    - _Requirements: H10.4, H10.5_
  - [x] 10.3 Hash_Package vectors test (`skeleton/packages/hash/tests`): TS counts loaded vectors against the file keys; `leaf_vector_prefixes_match_the_spec` and `canonical_object_with___proto___key_hashes_as_own_key`
    - Fails first: prefix test PIN (mutate a prefix constant); `__proto__` test fails if canonical drops the key; the count test fails if a list is skipped
    - _Requirements: H10.5, H10.6_
  - [x] 10.4 `kyrbeis-hash` canonical tests (replaces `rules.rs:151`): `canonical_top_level_keys_appear_in_utf16_order` and `escaping_property_forbids_raw_control_bytes`
    - **Property 4: Canonical output is ordered and clean**
    - **Validates: Requirements H10.6**
    - Fails first: mutate the sort to code point order; the test must fail (the old test could not)
    - _Requirements: H10.6_
  - [x] 10.5 Rust fixture test `kyrbeis-api/tests/web_fixtures.rs`: write `skeleton/fixtures/api/*.json` with `UPDATE_FIXTURES=1`; a second test fails on drift
    - Fails first: no fixture files; drift test fails when one fixture is edited
    - _Requirements: H11.1_
  - [x] 10.6 Web types test (Kit or app tests, one file): `api_types_match_rust_json_fixture` (`satisfies Record<keyof T, ...>` for `RevisionJson`, `DigestJson`, `InclusionJson`)
    - Fails first: no fixture loader
    - _Requirements: H11.2_
  - [x] 10.7 Invoice Trail web bundle test file: `web_bundle_verifies_offline` and `limiter_caps_in_flight_at_8` (move `IN_FLIGHT` to `lib/covering.ts`)
    - Fails first: no verifier dev dependency by path; `IN_FLIGHT` not importable; PIN mutation for the limiter: set it to 9
    - _Requirements: H11.3, H11.4_
  - [x] 10.8 Invoice Trail `changedFields` test file: `changedFields_missing_equals_null`, `changedFields_ignores_nested_key_order`, `changedFields_handles_toString_key`
    - **Property 5: `changedFields` ignores key order and missing keys**
    - **Validates: Requirements H11.5**
    - Fails first: current `JSON.stringify` and `a[k]`; change: `Object.hasOwn` and `lib/stable.ts`
    - H-group checkpoint: run pnpm test:all once
    - _Requirements: H11.5_

- [x] 11. H12: no file in Agent Witness
  - [x] 11.1 Witness crate tests (`apps/agent-witness/crates/witness/tests`): `missing_path_is_no_file`, `outside_path_is_kept_only_as_hash`, `old_redacted_row_reads_as_redacted`
    - Fails first: `PathField` has no `NoFile` variant (compile error)
    - Change per design "H12 design": `PathField`, `redact_path`, `line.rs`, `action_data` writes `path_state`
    - _Requirements: H12.1, H12.2_
  - [x] 11.2 Web `path_label.test.ts`: `path_label_shows_each_state`
    - Fails first: `translateAction` returns no `pathKind` from `path_state`
    - H-group checkpoint: run pnpm test:all once
    - _Requirements: H12.3_

- [x] 12. H13 and H14: one address, images
  - [x] 12.1 Base path tests (`base_path.test.tsx` in each Zone app): `every_href_stays_inside_base_path`, both `basePath.ts` files match their configs, and a `fetch` stub test for the three fetch callers
    - Fails first: no Base_Path exists
    - Change: `basePath` in both apps, prefix `ArtImage`, `metadata.icons`, fetches, Kit `SiteHeader` and `Button href`
    - _Requirements: H13.3, H13.4_
  - [x] 12.2 Site rewrites test (`site/web/tests`): `site_rewrites_both_zones` reads `rewrites()`
    - Fails first: none defined
    - Change: Site rewrites for `/witness/:path*` and `/invoices/:path*`; header and card links are same-site paths
    - _Requirements: H13.1, H13.2, H13.5_
  - [x] 12.3 Images test (Kit tests): `images_have_sizes_and_quality` (manifest against files on disk, configs, `sizes`)
    - Fails first: manifest sizes differ from the new files; configs lack `qualities`
    - Change: copy the new art into each `public/art`; update the Kit `ART` manifest from real file sizes; `images.qualities` `[75, 95]` in three configs; `quality={95}` in the three `ArtImage.tsx`; every image has `sizes`
    - _Requirements: H14.1, H14.2, H14.3, H14.4_

- [x] 13. H15: web leftovers
  - [x] 13.1 Kit tests (`skeleton/packages/console-kit/tests`): `legend_and_chips_announce_once`, `warning_glyph_is_mark_or_text`, `expected_leaf_has_sr_word_and_is_copyable`, `pending_seal_fallback_not_red`, `two_theme_switches_stay_in_sync` (mount two), `no_ghost_in_code_or_css` (code and CSS of the Kit and the apps, copy exempt), and stylesheet tests that use `ruleBody(css, selector)`
    - Move the existing `ruleBody` helper from `tokens.test.ts` into `tests/support` so every stylesheet test imports it; the stylesheet tests assert inside the named rule (mutate a value outside the rule; the test must still pass)
    - Fails first: current class names, copy and glyphs; one run for the whole file
    - _Requirements: H15.2, H15.3, H15.4, H15.5, H15.8, H15.10, H15.11_
  - [x] 13.2 Web app tests (test files of the three web apps): `brand_shown_once` (Site), `iso_shown_as_readable_time_element`, `lazy_proof_uses_kit_button`, `sandbox_client_validates_reply_shape` (malformed reply is refused, not cast), `no_em_dash_in_user_text` (all three apps and the Kit)
    - Fails first: current copy, markup and casts; one run per app test file, all recorded together
    - _Requirements: H15.1, H15.6, H15.7, H15.9, H15.12_

- [x] 14. H21: website polish (user reviews screenshots afterwards; no browser task)
  - [x] 14.1 Kit layout CSS tests (`skeleton/packages/console-kit/tests/layout.test.ts`, uses `ruleBody(css, selector)`): `header_is_flush_to_viewport`, `section_gaps_use_only_space_tokens`, `header_to_hero_gap_at_least_32_on_phones`, `header_to_hero_gap_at_least_64_on_desktop`
    - Fails first: `.kk-root` in `css/base.ts` has `padding:var(--space-4)` and `.kk-card` in `css/shapes.ts` has literal `16px 18px` padding
    - Change: remove padding from `.kk-root`; add a main/content container class that carries page padding; keep `.kk-header` at `top:0`, full width, no margin or inset; move section, hero, record, proof, tamper and card gaps to Space_Tokens; set the two minimum gaps (32 px base, 64 px from 900 px)
    - If the Kit space scale has no token or token sum that reaches 64 px, stop and tell the user before adding a token (design "H21 design")
    - _Requirements: H21.1, H21.2, H21.3, H21.4, H21.5_
  - [x] 14.2 App layout tests (`app_layout.test.tsx` in each of the three web apps): `header_is_outside_padded_container`
    - Fails first: the app root wraps the header in the padded Kit root
    - Change: each layout renders the header as a direct child of the root and puts page padding on `main` through the Kit content class from 14.1
    - _Requirements: H21.1, H21.6_
  - [x] 14.3 Kit theme switch test (`skeleton/packages/console-kit/tests/shapes.test.tsx`): `theme_switch_unselected_is_plain_ink_outline`, plus `theme_switch_selected_keeps_amber_fill`
    - Fails first: unselected chip rule has `border-style:dashed` and a blue border
    - Change: scope the quieter look to `.kk-theme-switch .kk-chip[aria-pressed="false"]`: solid 2px `var(--color-text)` outline, no blue; update any existing test that asserts the dashed look
    - User reviews screenshots of the header at 375 px and 1440 px afterwards
    - _Requirements: H21.7, H21.8_

- [x] 15. H17: source rules as tests (departure from H20.1 order, placed after H21)
  - [x] 15.1 Hash_Package source test (`skeleton/packages/hash/tests`): `src_has_no_node_imports_or_any`, with a negative case on an in-memory string
    - _Requirements: H17.1_
  - [x] 15.2 `kyrbeis-hash` source test: `hash_and_merkle_sources_have_no_unwrap_unsafe_float_or_io`, also reading `kyrbeis-ledger/src/domain/merkle`, with a negative case on an in-memory string
    - _Requirements: H17.2_
  - [x] 15.3 `kyrbeis-pg` layering test: `kyrbeis_pg_layering`
    - If the scan fails on a real file, split that file in the same task
    - _Requirements: H17.3_
  - [x] 15.4 `kyrbeis-verification` test: `verification_files_are_at_most_280_lines`
    - If the scan fails on a real file, split that file in the same task
    - _Requirements: H17.4_
  - [x] 15.5 `kyrbeis-api/tests/layering.rs`: `http_deps_are_optional_behind_feature` (reads both `Cargo.toml` files)
    - H-group checkpoint: run pnpm test:all once
    - _Requirements: H17.5_

- [-] 16. Stop and send the report
  - Send per task: the test names, the failing line seen first, now passing, any departure from the design
  - List DB tests not run because Docker was off, and PIN tasks with their mutation lines
  - Wait for the user before starting task 17
  - _Requirements: H20.2_

- [~] 17. Final checks (H20.3)
  - `pnpm lint`: zero errors, zero warnings
  - `pnpm test:all` with Docker running: zero skipped Db_Tests
  - `cargo clippy --workspace -- -D warnings` and `cargo fmt --check`
  - `pnpm -r test`, typecheck, and the three web builds
  - Mutation spot check: remove each check named in H2 to H4 one at a time, see a test fail, revert, log each
  - Line counts: no source file over 280 lines (`vectors.json` exempt, Risk 3)
  - Secret grep and em dash grep over the repo
  - Run the Reviewer agent and report its findings
  - _Requirements: H20.3, H19.5, H19.6_

## Notes

- All tests-first sub-tasks are required; none is optional.
- Departures from H20.1: H21 (website polish) sits after H15; H17 sits after H21. H17 was already taken by "source rules as tests", so website polish is H21.
- H18.1 is read per test file from task 5 on: one failing run and one passing run per file, not per test.
- Accepted by the user: the mutation run is the failing-first run for PIN tasks (design Risk 2); `vectors.json` is exempt from the line limit (Risk 3); H2 resolved as options 1 and 2 (Risk 1).
- H21 is checked by CSS-rule tests only. The user reviews screenshots afterwards.
- Task 4.3 to 4.5 depended on the user's answer in 4.2.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["2.1"] },
    { "id": 3, "tasks": ["2.2"] },
    { "id": 4, "tasks": ["2.3"] },
    { "id": 5, "tasks": ["3.1"] },
    { "id": 6, "tasks": ["3.2"] },
    { "id": 7, "tasks": ["4.1"] },
    { "id": 8, "tasks": ["4.2"] },
    { "id": 9, "tasks": ["4.3"] },
    { "id": 10, "tasks": ["4.4"] },
    { "id": 11, "tasks": ["4.5"] },
    { "id": 12, "tasks": ["4.6"] },
    { "id": 13, "tasks": ["5.1"] },
    { "id": 14, "tasks": ["5.2"] },
    { "id": 15, "tasks": ["5.3"] },
    { "id": 16, "tasks": ["5.4"] },
    { "id": 17, "tasks": ["6.1"] },
    { "id": 18, "tasks": ["6.2"] },
    { "id": 19, "tasks": ["6.3"] },
    { "id": 20, "tasks": ["6.4"] },
    { "id": 21, "tasks": ["7.1"] },
    { "id": 22, "tasks": ["7.2"] },
    { "id": 23, "tasks": ["7.3"] },
    { "id": 24, "tasks": ["8.1"] },
    { "id": 25, "tasks": ["8.2"] },
    { "id": 26, "tasks": ["8.3"] },
    { "id": 27, "tasks": ["8.4"] },
    { "id": 28, "tasks": ["8.5"] },
    { "id": 29, "tasks": ["9.1"] },
    { "id": 30, "tasks": ["9.2"] },
    { "id": 31, "tasks": ["9.3"] },
    { "id": 32, "tasks": ["10.1"] },
    { "id": 33, "tasks": ["10.2"] },
    { "id": 34, "tasks": ["10.3"] },
    { "id": 35, "tasks": ["10.4"] },
    { "id": 36, "tasks": ["10.5"] },
    { "id": 37, "tasks": ["10.6"] },
    { "id": 38, "tasks": ["10.7"] },
    { "id": 39, "tasks": ["10.8"] },
    { "id": 40, "tasks": ["11.1"] },
    { "id": 41, "tasks": ["11.2"] },
    { "id": 42, "tasks": ["12.1"] },
    { "id": 43, "tasks": ["12.2"] },
    { "id": 44, "tasks": ["12.3"] },
    { "id": 45, "tasks": ["13.1"] },
    { "id": 46, "tasks": ["13.2"] },
    { "id": 47, "tasks": ["14.1"] },
    { "id": 48, "tasks": ["14.2"] },
    { "id": 49, "tasks": ["14.3"] },
    { "id": 50, "tasks": ["15.1"] },
    { "id": 51, "tasks": ["15.2"] },
    { "id": 52, "tasks": ["15.3"] },
    { "id": 53, "tasks": ["15.4"] },
    { "id": 54, "tasks": ["15.5"] },
    { "id": 55, "tasks": ["16"] },
    { "id": 56, "tasks": ["17"] }
  ]
}
```
