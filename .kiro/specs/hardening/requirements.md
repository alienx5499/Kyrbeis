# Requirements Document
## Introduction
An independent audit found holes in trust code that the tests did not catch: the proof verifier, the offline bundle verifier, the sandbox limits, the token compare and money parsing. This feature closes each hole test first, adds the missing tests, adds Biome, serves the three web apps from one address, fixes the leftovers of the web-design review and polishes the website header, spacing and theme switch (H21).
Kyrbeis detects tampering; it does not prevent it. Copy says "without being detected" and "once confirmed".
Out of scope: new product features, any change to an existing vector, any new runtime dependency.
## Glossary
- **Hardening_Work**: all changes of this spec.
- **Biome**: `@biomejs/biome`, the formatter and linter, version 2.6.6.
- **Verifier**: the offline bundle verifier in `apps/invoice-trail/verifier/src` (`check.ts`, `revision.ts`, `ui.ts`).
- **Hash_Package**: `@kyrbeis/hash` (`skeleton/packages/hash`).
- **Vectors**: `skeleton/vectors/vectors.json`.
- **Bundle**: the Invoice Trail proof bundle: an invoice, its history and proofs for offline checking.
- **Trusted_Proxy_Setting**: the env `KYRBEIS_TRUSTED_PROXY`; `1` means the proxy header names the client.
- **Db_Test**: a test that needs `DATABASE_URL` or `KYRBEIS_SANDBOX_DATABASE_URL`.
- **Require_Db_Mode**: env `KYRBEIS_REQUIRE_DB=1`.
- **Test_All_Script**: `scripts/test-all.sh`, run as `pnpm test:all`.
- **Site**: `site/web`. **Zone**: one of the two app projects behind the Site: Agent Witness at `/witness`, Invoice Trail at `/invoices`.
- **Base_Path**: the `basePath` of a Zone.
- **Path_State**: one of `repo`, `no_file`, `outside_repo`, `redacted`.
- **Kit**: `@kyrbeis/console-kit`.
- **Task_Report**: the written result of one task: test names, the first failing line, the passing run, any departure from the design.
- **Space_Token**: a Kit spacing custom property `--space-N` from the Kit tokens (`tokens.ts`). A sum of Space_Tokens in `calc()` also counts.
- **Kit_Root**: the `.kk-root` wrapper element of the Kit. **Header_Rule**: the `.kk-header` CSS rule. **Content_Container**: the `main` element (or its Kit class) that carries page padding.
- **Section_Gap**: any `gap`, `padding` or `margin` value in the CSS of the hero, record, proof, tamper and card sections.
- **Theme_Chip**: one chip of the Kit `ThemeSwitch` (`.kk-theme-switch .kk-chip`). **Ink**: the Kit text colour `--color-text`.
## Requirements
### H1: Biome
**User Story:** As a maintainer, I want one formatter and linter, so that style is checked the same way everywhere.
#### Acceptance Criteria
1. THE repository SHALL hold `@biomejs/biome` at exactly `2.6.6` as a root dev dependency and a root `biome.json` whose `$schema` matches that version.
2. THE `biome.json` SHALL set: `vcs` off; formatter on with 2 spaces, line width 100, double quotes, semicolons always; linter on with the recommended preset; organize imports on.
3. THE `biome.json` `files.includes` SHALL skip `node_modules`, `dist`, `.next`, `.vercel`, `target`, `next-env.d.ts`, `*.tsbuildinfo`, `.env*`, `skeleton/vectors`, Markdown, `public/` art and the generated `verify.html`.
4. THE root `package.json` SHALL define `"lint": "biome check ."`, `"format": "biome format --write ."` and `"check": "biome check --write ."`.
5. THE CI workflow SHALL run `pnpm lint`.
6. THE `tech.md` and `testing.md` steering files SHALL each gain one line naming Biome and `pnpm lint`.
7. WHEN Biome is added, THE Hardening_Work SHALL deliver it as its own task, before any format pass.
8. WHEN `pnpm check` is run once over existing code, THE Hardening_Work SHALL report that run as its own task and its own commit.
9. AFTER that run, THE Hardening_Work SHALL fix remaining lint errors by hand; a suppression SHALL be a single `biome-ignore` comment that states its reason, and no rule SHALL be switched off in `biome.json` to hide findings.
10. AFTER the format pass, THE existing tests SHALL be run once and pass, to show that no behaviour changed.
### H2: The offline Bundle cannot be truncated
**User Story:** As a CA, I want a Bundle that hides its newest revision to fail, so that a shortened history is detected.
#### Acceptance Criteria
1. THE Bundle SHALL carry the newest Revision's version and inclusion proof as of the covering Digest.
2. WHEN the Verifier checks a Bundle, THE Verifier SHALL fail it unless the revision list ends at that newest version.
3. IF a Bundle drops its newest Revision and rewrites `current` to match, THEN THE Verifier SHALL return `ok` false with a reason.
4. IF the API cannot supply what H2.1 to H2.3 need, THEN the work SHALL stop and the user SHALL be told before any design goes on; an API change that breaks an existing client is covered by H19.2.
5. THE Verifier SHALL state in its note that the check covers the newest version as of the Digest only.
#### Required tests
- `truncated_bundle_is_flagged`: drop the last revision, fix `current`; fails today.
- `tip_seq_must_match_tree_size`: a Digest whose `tip_seq` and `tree_size` disagree is flagged; fails today.
### H3: The proof verifier rejects crafted paths
**User Story:** As a verifier, I want a wrong path length refused, so that a forged proof cannot pass.
#### Acceptance Criteria
1. WHEN a path is too short for the sizes, THE Hash_Package SHALL make `verifyInclusion` and `verifyConsistency` return false.
2. WHEN a path holds one hash too many, THE Hash_Package SHALL return false, also when the given root was recomputed to match.
3. THE size checks SHALL decide these cases, not the root compare.
#### Required tests
- `inclusion_rejects_short_path_against_inner_node_root`: leaf 0 of 2, empty path, root equals the leaf; fails if the final `s===0` check is dropped.
- `inclusion_rejects_extra_hash_with_recomputed_root`: valid path plus `x`, root `nodeHash(x, root)`; fails if step 4a is removed.
- `consistency_rejects_short_path_against_inner_node_root`: fails if the step-7 `s===0` check is dropped.
- `consistency_rejects_each_flipped_path_hash_up_to_64` (Rust): flipping any one path hash for sizes up to 64 is rejected.
### H4: Every Verifier check is pinned
**User Story:** As a maintainer, I want each check tested by a failing case, so that removing one check breaks a test.
#### Acceptance Criteria
1. FOR each check in `check.ts` and `revision.ts`, THE Verifier test SHALL change exactly one thing and assert the exact reason text.
2. WHEN the input is malformed JSON or any wrong shape, THE `verifyBundle` function SHALL return `ok` false and SHALL NOT throw.
3. WHEN only a bundle error exists, THE Verifier SHALL return `ok` false.
4. WHEN a reason or anchor text is shown, THE Verifier UI SHALL show it as text, never as HTML.
5. WHEN the anchor is confirmed, THE Verifier UI SHALL show the Bitcoin block, and the honest note SHALL require that block for a confirmed claim (I11.5).
#### Required tests
`check.test.ts`, one failing case each:
- `wrong_document_id_fails_with_reason`
- `forged_leaf_hash_matching_tampered_content_fails_on_inclusion`: tamper data, recompute `leaf_hash`; expects "inclusion proof does not reach the digest root".
- `stale_leaf_hash_with_valid_proof_fails`
- `leaf_index_not_seq_fails`
- `proof_tree_size_not_digest_fails`
- `seq_beyond_tip_fails`
- `equal_seq_twice_fails`: catches `<=` changed to `<`.
- `version_gap_fails`
- `current_differs_from_newest_fails`
- `wrong_digest_root_fails`: one byte of `digest.root` flipped.
- `bundle_error_alone_makes_ok_false`
- `malformed_bundle_json_shapes_never_throw`: fast-check replaces `revisions`, `inclusion.path` or `digest` with random JSON including null, numbers and `__proto__` keys.

Verifier UI (jsdom):
- `render_reason_is_text_not_html`: reason `<img src=x onerror=...>` shows as text and creates no `img` element.
- `anchor_confirmed_shows_bitcoin_block`
- `anchor_string_shown_verbatim`
- `honest_note_requires_block_for_confirmed`
- `unreadable_json_shows_message`
### H5: The sandbox limits cannot be bypassed
**User Story:** As the operator, I want the sandbox rate limit to hold, so that a visitor cannot create unlimited sandboxes.
#### Acceptance Criteria
1. WHERE the Trusted_Proxy_Setting is `1`, THE Sandbox_Route SHALL take the client address from the proxy header `true-client-ip`.
2. IF the Trusted_Proxy_Setting is unset or not `1`, THEN THE Sandbox_Route SHALL ignore that header and use the socket address.
3. THE Render deploy file SHALL set the Trusted_Proxy_Setting to `1`.
4. THE rate limit SHALL allow 5 sandboxes per address per hour and answer the 6th with 429 `sandbox_rate_limited`.
5. THE rate-limit test SHALL run with the memory sandbox backend and no Postgres.
6. IF a request declares `Content-Length` above the 1 MiB cap, THEN THE API SHALL answer 413 before reading the body.
7. WHEN a digest job and an anchor job have run, THE API SHALL have written no digest, outbox, anchor or mirror entry for a sandbox Ledger (S5.2, S5.4).
#### Required tests
- `sandbox_http_rate_limit_without_postgres`: 6th `POST /sandbox` from one address within an hour gets 429.
- `sandbox_spoofed_client_ip_header_cannot_bypass_limit`: rotating `true-client-ip` without the setting yields at most 5 sandboxes per hour.
- `content_length_over_cap_rejected_before_body_read`: `Content-Length` 1048577 with a stalled body gets 413 at once; kills surviving mutant 30.
- `sandbox_is_not_anchored_after_real_digest_and_anchor_pass`: one `digest_job` and one `anchor_job` leave a sandbox Ledger without digest, outbox, anchor or mirror entry.
### H6: The write token compare stays constant time
**User Story:** As the operator, I want a token compare that leaks no timing, so that the token cannot be guessed byte by byte.
#### Acceptance Criteria
1. THE write-token check SHALL compare SHA-256 digests with `ct_eq`.
2. THE source of `src/http/auth.rs` SHALL contain no `==` on token bytes or digests.
#### Required tests
- `token_compare_is_constant_time`: a source grep fails if `ct_eq` is gone or `==` is used on token bytes.
### H7: Money parsing is strict
**User Story:** As an accountant, I want malformed amounts refused, so that no wrong amount is stored.
#### Acceptance Criteria
1. WHEN `Paisa::parse_rupees` gets a malformed form, THE function SHALL return `MalformedAmount`.
2. THE rounding SHALL be half up, pinned by a table.
3. WHEN `formatInr` gets a negative zero, THE web SHALL show no sign; leading zeros SHALL be stripped; malformed input SHALL be refused.
#### Required tests
- `paisa_parse_rejects_malformed_forms`: `""`, `"01"`, `"00.5"`, `"1."`, `".5"`, `"+1"`, `"1e3"`, `" 1"`, `"1,000"`, `"₹1"`.
- `div_round_half_up_table`: (5,10)=1, (15,10)=2, (14,10)=1, (-5,10)=0.
- `formatInr_negative_zero_has_no_sign`, `formatInr_strips_leading_zeros`.
- `formatInr_rejects_malformed`: `"1.5"`, `""`, `"--1"`, `"+5"`.
### H8: Database tests cannot pass by skipping
**User Story:** As a maintainer, I want a missing database to fail the run, so that green means the Db_Tests really ran.
#### Acceptance Criteria
1. WHILE Require_Db_Mode is on, IF `DATABASE_URL` or `KYRBEIS_SANDBOX_DATABASE_URL` is unset, THEN every skip helper SHALL panic.
2. THE CI workflow SHALL set Require_Db_Mode and both URLs.
3. WHEN `pending.ots` or `confirmed.ots` is missing, THE anchoring tests SHALL fail (ANC-15.1, ANC-16.4).
4. WHEN a read port fails, THE verification service SHALL return the error and no report (V-REP.4).
5. THE migration SHALL change nothing when run twice (PGJ-3.2); read methods SHALL write no row (PGJ-11.4); store errors SHALL carry no SQL text or connection string (PGJ-16.2).
6. THE digest issue SHALL take time from `Clock::now()` and the id from `IdGenerator::digest_id()` (JRN-14.4).
#### Required tests
- `pg_tests_fail_when_required_db_missing`: fails if Require_Db_Mode is on, a URL is unset and a Db_Test still passes.
- `fixtures_must_exist`: missing `pending.ots` and `confirmed.ots` fail.
- `app_service_each_read_port_failure_returns_error_and_no_report`: journal, digest, anchor and mirror port errors are not swallowed and leave no partial report.
- `migrate_twice_changes_nothing`: schema, triggers and `_sqlx_migrations` rows.
- `read_methods_write_no_row`: `load_tip`, `revisions`, `list`, `get` change no row or outbox count.
- `journal_and_digest_store_errors_have_no_sql_or_url`: a store error after `pool.close()` has no SQL text or connection string.
- `issue_digest_uses_clock_and_id_generator`
### H9: Secrets stay out of output and repo
**User Story:** As the operator, I want no secret in logs or files, so that nothing leaks.
#### Acceptance Criteria
1. WHEN the API starts or a request fails, THE tracing output SHALL hold no write token, `DATABASE_URL` or mirror token (CFG-1.5, W7.4, I13.4).
2. THE `KYRBEIS_SANDBOX_DATABASE_URL` name SHALL appear in no `kyrbeis-api` source other than `config.rs` and `compose.rs` (S8.4).
3. THE repository, fixtures included, SHALL hold no secret-like value (NFR-1.4, W10.8, I15.9).
#### Required tests
- `config_secrets_never_in_tracing_output`: captured lines from startup and from a failed request.
- `sandbox_secret_url_read_only_in_config_and_compose`
- `no_secret_like_values_in_repo`
### H10: Shared Vectors gain cases
**User Story:** As an implementer in any language, I want broader shared vectors, so that Rust and TypeScript cannot drift.
#### Acceptance Criteria
1. THE Vectors SHALL only gain entries; no existing entry SHALL change.
2. THE Vectors SHALL gain: NFC-normalised keys; UTF-16 versus code point key order; 2^53-1 accepted; negative integers and negative paisa; empty and nested objects and arrays; string escapes.
3. THE Vectors SHALL gain one reject vector for each `HashError` code.
4. THE Rust reject test SHALL map every `HashError` code to its own name, with no `Other`, before the new reject vectors are added.
5. THE Rust and TypeScript tests SHALL each check every vector.
6. THE canonical output SHALL keep top-level and `meta` keys in UTF-16 order and hold no raw byte below 0x20.
#### Required tests
- `canonical_top_level_keys_appear_in_utf16_order`: replaces the fake test at `rules.rs:151`.
- `escaping_property_forbids_raw_control_bytes`
- `leaf_vector_prefixes_match_the_spec`: leaf prefixes `6c2e50f3`, `4555a266`, `eec918c0`, `08442ae9` and node prefix `58b0392b` do not drift.
- `canonical_object_with___proto___key_hashes_as_own_key` (Hash_Package).
### H11: Web data contracts
**User Story:** As a maintainer, I want web types checked against real API replies, so that they cannot drift from Rust.
#### Acceptance Criteria
1. A Rust test SHALL write one JSON fixture per API route used by a web app, from real replies.
2. THE web tests SHALL check every `RevisionJson`, `DigestJson` and `InclusionJson` key against those fixtures.
3. A Bundle made by the Invoice Trail web download SHALL pass `verifyBundle`.
4. THE web request limiter SHALL hold at most 8 requests in flight.
5. THE `changedFields` function SHALL treat a missing key as null, ignore nested key order and handle a key named `toString`.
#### Required tests
- `api_types_match_rust_json_fixture`
- `web_bundle_verifies_offline`: `assembleBundle` over fixtures from the Rust sample, then `verifyBundle`.
- `limiter_caps_in_flight_at_8`: `stats.peak <= 8` with 40 slow requests.
- `changedFields_missing_equals_null`, `changedFields_ignores_nested_key_order`, `changedFields_handles_toString_key`.
### H12: No file in Agent Witness
**User Story:** As a reviewer, I want "no file" kept apart from "redacted", so that the record says what really happened.
#### Acceptance Criteria
1. THE witness crate SHALL store the Path_State `repo`, `no_file` (the tool has no path), `outside_repo` (kept only as a hash) and `redacted` (a real redaction only).
2. WHEN a stored row has the old value `[redacted]`, THE reader SHALL read it as `redacted`.
3. THE web SHALL show "no file", "outside the repo, kept only as a hash" and "redacted" from the Path_State.
#### Required tests
- `missing_path_is_no_file`, `outside_path_is_kept_only_as_hash`, `old_redacted_row_reads_as_redacted` (witness crate).
- `path_label_shows_each_state` (web).
### H13: One address
**User Story:** As a visitor, I want one address for the whole site, so that I never meet three origins.
#### Acceptance Criteria
1. THE Site SHALL serve at the root and forward `/witness/*` and `/invoices/*` to the two Zones with Next.js rewrites.
2. THE env `NEXT_PUBLIC_AGENT_WITNESS_URL` and `NEXT_PUBLIC_INVOICE_TRAIL_URL` SHALL name the Zone origins.
3. THE Agent Witness Base_Path SHALL be `/witness` and the Invoice Trail Base_Path SHALL be `/invoices`.
4. THE links, images, favicon, API routes and fetches of each Zone SHALL work under its Base_Path.
5. THE header links between apps SHALL be same-site paths.
#### Required tests
- `every_href_stays_inside_base_path`: render each app's links; each `href` starts with its Base_Path or is a same-site Zone path.
### H14: Images
**User Story:** As a visitor, I want sharp images that load at the right size, so that each screen gets its own file.
#### Acceptance Criteria
1. THE `public/art` folder of every app SHALL hold the new art copied from `~/Developer/WeMakeDevs/hackathons/kiro/kiroween/assets/web/` (2560 px masters at quality 95, seal 640 px), replacing old copies.
2. THE Kit art manifest SHALL hold the new sizes.
3. THE `next.config.ts` of all three web apps SHALL set `images.qualities` to `[75, 95]`, and every `next/image` SHALL use quality 95.
4. EVERY image SHALL have a `sizes` value.
#### Required tests
- `images_have_sizes_and_quality`: every image has `sizes`; every config has `[75, 95]`; the manifest matches the files on disk.
### H15: Web leftovers
**User Story:** As a visitor, I want the web-design review leftovers fixed, so that the site reads and behaves correctly.
#### Acceptance Criteria
1. THE Site SHALL show the brand "Kyrbeis" once, with no repeated app name.
2. THE code and CSS names SHALL say "superseded" where they said "ghost"; copy MAY keep "ghost".
3. THE struck `expected_leaf` SHALL carry a screen-reader word and SHALL be copyable.
4. THE Legend and the chips SHALL not announce a word twice.
5. THE warning glyph SHALL become the verified or tampered Mark, or text.
6. WHEN an ISO timestamp is shown, THE web SHALL show a readable date and time, with the ISO value in the `dateTime` of a `time` element.
7. THE LazyProof SHALL use the Kit Button.
8. WHILE a seal is pending, THE seal fallback SHALL NOT be red.
9. THE sandbox client SHALL validate the reply shape instead of casting.
10. THE stylesheet tests SHALL assert values inside the named rule, not anywhere in the stylesheet.
11. THE two ThemeSwitch instances SHALL stay in sync.
12. THE user-visible text SHALL hold no em dash.
### H16: One command tests everything
**User Story:** As a maintainer, I want one command that tests against real Postgres, so that no Db_Test is skipped by accident.
#### Acceptance Criteria
1. THE Test_All_Script SHALL start `skeleton/docker-compose.yml` (Postgres 17) and wait until it is healthy.
2. THE Test_All_Script SHALL create the `sandbox_tamper` login role with a random run-time password, as `.github/workflows/ci.yml` does, and SHALL never print the password.
3. THE Test_All_Script SHALL export `DATABASE_URL`, `KYRBEIS_SANDBOX_DATABASE_URL` and `KYRBEIS_REQUIRE_DB=1`, then run `cargo nextest run --workspace` and `pnpm -r test`.
4. THE Test_All_Script SHALL stop the container at the end through a `trap`, and SHALL exit with the exit code of the tests.
5. IF Docker is not running, THEN THE Test_All_Script SHALL exit non-zero with a clear message.
6. THE root `package.json` SHALL define `"test:all"`; `testing.md` SHALL gain one line pointing to it.
#### Required tests
- `script_has_trap_require_db_and_no_password`: a plain-bash shell test, run from a Rust or Node test, checks the `trap`, the `KYRBEIS_REQUIRE_DB` export and no hard-coded password.
### H17: Source rules enforced by tests
**User Story:** As a maintainer, I want layering and file rules checked by tests, so that they cannot erode.
#### Acceptance Criteria
1. THE Hash_Package source SHALL hold no Node import, no `any` and no file over 280 lines (HTS-10.4, HTS-10.5).
2. THE `kyrbeis-hash` source and `kyrbeis-ledger` `src/domain/merkle` SHALL hold no `unwrap`, `expect`, `unsafe`, `f32`, `f64`, `std::fs` or `async` (HSH-10, MRK-6).
3. THE `kyrbeis-ledger` crate SHALL not reference `sqlx` or `postgres`, `kyrbeis-pg` SHALL use no `query!` macro, and no `kyrbeis-pg` file SHALL exceed 280 lines (PGJ-1.2 to 1.4).
4. THE verification files SHALL be at most 280 lines (V-LAY.6).
5. THE `reqwest` and `tokio` dependencies of `kyrbeis-btc-headers` and `kyrbeis-mirror` SHALL be optional behind the `http` feature (HDR-1.3).
#### Required tests
- `src_has_no_node_imports_or_any` (Hash_Package).
- `hash_and_merkle_sources_have_no_unwrap_unsafe_float_or_io`
- `kyrbeis_pg_layering`
- `verification_files_are_at_most_280_lines`
- `http_deps_are_optional_behind_feature`
### H18: Test first
**User Story:** As a reviewer, I want proof that each test can fail, so that no test is fake.
#### Acceptance Criteria
1. FOR every task, THE implementer SHALL write the named test, run it once and see it fail for the stated reason, record that failure line in the Task_Report, change the code, then run once and see it pass.
2. IF a test passes before the code change, THEN THE test SHALL be treated as wrong and fixed first.
3. THE implementer SHALL run each task's tests once with the narrowest target, apart from the failing-first run.
4. WHEN a run returns -1 with no output, THE implementer SHALL treat it as a timeout, start it once in the background and read the result.
5. IF a permission rule blocks a write, THEN THE implementer SHALL stop and tell the user the path and the exact content.
6. THE Db_Tests SHALL run through `pnpm test:all` once it exists, with Docker running; IF Docker is not running, THEN THE report SHALL say so and those tests SHALL NOT be marked checked.
### H19: Constraints
**User Story:** As the owner, I want fixed limits on this work, so that it stays safe and small.
#### Acceptance Criteria
1. THE Hardening_Work SHALL change Rust and TypeScript freely, except that the hashing rules and Vectors SHALL only gain vectors.
2. IF an item needs an API shape change that breaks an existing client, THEN the work SHALL stop and the user SHALL be told first.
3. THE Hardening_Work SHALL add no runtime dependency; `@biomejs/biome` is the only new dependency and it is a dev dependency.
4. THE layering SHALL stay: domain code has no I/O, application code talks to ports, adapters know only wire formats, and wiring sits in the composition root.
5. EVERY file SHALL have at most 280 lines, and a doc comment SHALL be one line and only where the why is not obvious.
6. NO file, fixtures included, SHALL hold a secret-looking value.
7. THE code SHALL send no loop with one request per item when one request can carry them, SHALL keep a fixed request count per page, and SHALL read each document once per command.
### H20: Delivery order
**User Story:** As the owner, I want a fixed order and a report before the last task, so that I can review as work goes.
#### Acceptance Criteria
1. THE Hardening_Work SHALL run in this order: add Biome (H1), then the one-time `pnpm check` pass (H1), then H16, then H2 to H9, then H10 and H11, then H12, then H13 and H14, then H15, then the task "Final checks".
2. BEFORE "Final checks", THE implementer SHALL give the user a report: per task the test names, the first failing line, the passing result, and any departure from the design.
3. THE task "Final checks" SHALL be last and SHALL hold: Biome lint with zero errors and warnings; `pnpm test:all` with Docker and zero skipped Db_Tests; clippy; `cargo fmt --check`; `pnpm -r test`; typecheck and the three builds; a mutation spot check that removes each check named in H2 to H4 one at a time and sees a test fail; line counts; a secret grep; an em dash grep; a run of the Reviewer agent.
### H21: Website polish
H17 is already "Source rules enforced by tests", so this requirement is H21. Delivery position: after H15, before H17 (see H20 and tasks Notes).

**User Story:** As a visitor, I want a header at the top edge, an even vertical rhythm and a clear theme switch, so that the pages look finished.
#### Acceptance Criteria
1. THE Kit_Root SHALL carry no padding and no margin; page padding SHALL sit only in a Content_Container.
2. THE header SHALL sit flush to the browser: `top` 0, full viewport width, its bottom line running edge to edge; THE Header_Rule SHALL set no margin, no `left` or `right` inset and no width below 100%. At 1440 px the header SHALL start at left 0, top 0 and be 1440 px wide.
3. EVERY Section_Gap SHALL use only Space_Tokens (or `0`); no `px` or `rem` literal SHALL remain in those values.
4. THE gap between the header and the hero heading SHALL be at least 32 px at every width, phones included.
5. FROM 900 px viewport width, THE gap between the header and the hero heading SHALL be at least 64 px.
6. IN each web app, THE header SHALL be a direct child of the root and outside the padded Content_Container.
7. WHILE a Theme_Chip is not selected, THE Theme_Chip SHALL show a plain solid outline in Ink, with no dashed border and no blue border.
8. WHILE a Theme_Chip is selected, THE Theme_Chip SHALL keep its amber fill, so the selected chip reads at a glance.
9. THE checks SHALL be stylesheet tests that read rule bodies with `ruleBody(css, selector)` (H15.10); no browser-based test is required. The user reviews screenshots afterwards.
#### Required tests
- `header_is_flush_to_viewport`: the Kit_Root rule holds no padding or margin; the Header_Rule has `top:0` and no margin, `left`, `right`, `inset` or width under 100%.
- `section_gaps_use_only_space_tokens`: every Section_Gap value in the layout and shape CSS is `0`, a `var(--space-N)` or a `calc` of those.
- `header_to_hero_gap_at_least_32_on_phones` and `header_to_hero_gap_at_least_64_on_desktop`: the token values resolved from `tokens.ts` meet the minimum.
- `header_is_outside_padded_container` (each web app).
- `theme_switch_unselected_is_plain_ink_outline` and `theme_switch_selected_keeps_amber_fill`.
