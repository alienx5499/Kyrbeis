# Implementation Plan: Console Kit

## Overview

Build `skeleton/packages/console-kit` in dependency order. Each step writes its tests first, then the code. Layout, signatures and flows are in `design.md`; rules are in `requirements.md`.

## Execution rules

- Run each task's tests once with the package test command (for task 12, the one cargo nextest target for kyrbeis-api config).
- A run that returns -1 with no output is a timeout. Start it once in the background, read the result, and move on.
- No extra re-runs, no show-it-failing steps, no checkpoints that wait for the user.
- If a permission rule blocks a write, stop and tell the user the path and the exact content.
- STOP BEFORE the "Final checks" task and send the user a report: tasks done, tests per task with pass counts, anything that timed out without a result, and any departure from the design.
- "Final checks" must NOT be started automatically.

## Tasks

- [x] 1. Package scaffold
  - [x] 1.1 Create package config
    - `package.json`, `tsconfig.json`, `vitest.config.ts`, `tests/tsconfig.json`, empty `src/index.ts`
    - _Requirements: C12.1, C12.2_
  - [x] 1.2 Create test support helpers
    - `tests/support/vectors.ts`, `fakeFetch.ts`, `flip.ts`; a vectors test that the leaf hash assumption holds
    - _Requirements: C13.1, C13.7_

- [x] 2. Tokens and theme
  - [x] 2.1 Write `tests/tokens.test.ts`
    - Contrast in both themes, no animation under reduced motion, CSS variables only, hex wrapping rule
    - _Requirements: C8.4, C8.5, C9.1, C9.2_
  - [x] 2.2 Implement `tokens.ts`, `styles.ts`, `theme.tsx`
    - _Requirements: C8.2, C8.4, C8.5, C9.1, C9.2, C9.3, C9.4_

- [x] 3. API client
  - [x] 3.1 Write `tests/api.test.ts`
    - Includes `api_client_maps_error_body` and `api_client_never_sends_authorization`; the eight method-to-URL pairs
    - _Requirements: C1.1, C1.2, C1.3, C2.1, C2.2, C13.7_
  - [x] 3.2 Implement `api-types.ts` and `api.ts`
    - _Requirements: C1.1, C1.5, C2.1, C2.2, C5.1, C6.1_

- [x] 4. Shared lib and views
  - [x] 4.1 Write tests for hex, links, `useResource`, `LiveRegion`, `StateViews`, `HexValue`
    - Put them in `tests/states.test.tsx` and `tests/lib.test.ts`
    - _Requirements: C2.4, C8.1, C8.3, C8.6_
  - [x] 4.2 Implement `lib/hex.ts`, `lib/links.ts`, `lib/useResource.ts`, `lib/liveRegion.tsx`, `views/StateViews.tsx`, `views/HexValue.tsx`
    - _Requirements: C2.3, C2.4, C8.1, C8.3, C8.6, C9.2_

- [x] 5. ProofPath
  - [x] 5.1 Write `tests/proof-path.test.tsx`
    - `proof_path_shows_verified_for_valid_proof` over every vector entry; `proof_path_shows_failed_for_flipped_byte`; leaf mismatch, bad hex, size mismatch
    - _Requirements: C3.1, C3.2, C3.3, C3.4, C3.5, C3.6, C13.1, C13.2_
  - [x] 5.2 Write `tests/proof-path-property.test.tsx`
    - **Property 1: Any single-byte change to a valid proof fails**
    - 256 runs, `// proves C3`, seeds to `tests/regressions/`
    - **Validates: Requirements C3.7, C13.3**
  - [x] 5.3 Implement `lib/mismatch.ts` and `components/ProofPath.tsx`
    - _Requirements: C3.1, C3.2, C3.3, C3.4, C3.5, C3.6, C8.3_

- [x] 6. AnchorBadge
  - [x] 6.1 Write `tests/anchor-badge.test.tsx`
    - `anchor_badge_pending_then_confirmed`, `anchor_badge_never_confirmed_without_height`
    - _Requirements: C5.2, C5.3, C5.4, C5.5, C13.4_
  - [x] 6.2 Implement `components/AnchorBadge.tsx`
    - _Requirements: C5.2, C5.3, C5.4, C5.5, C8.3, C9.4_

- [x] 7. RevisionHistory
  - [x] 7.1 Write `tests/revision-history.test.tsx`
    - `revision_history_fades_superseded_rows`; order, "No reason given", deletion, `onSelect`
    - _Requirements: C4.1, C4.2, C4.3, C4.4, C4.5, C13.5_
  - [x] 7.2 Implement `components/RevisionHistory.tsx`
    - _Requirements: C4.1, C4.2, C4.3, C4.4, C4.5, C9.3_

- [x] 8. TamperAlarm
  - [x] 8.1 Write `tests/tamper-alarm.test.tsx`
    - `tamper_alarm_names_each_finding_kind`, `tamper_alarm_clean_and_incomplete_states`
    - _Requirements: C6.2, C6.3, C6.4, C6.5, C6.6, C6.7, C13.6_
  - [x] 8.2 Implement `components/findings.ts` and `components/TamperAlarm.tsx`
    - _Requirements: C6.2, C6.3, C6.4, C6.5, C6.6, C6.7, C8.3_

- [x] 9. JournalExplorer and exports
  - [x] 9.1 Write `tests/explorer.test.tsx`
    - Digest list, document history, proof and anchor on pick, one failing route leaves other parts usable
    - _Requirements: C7.1, C7.2, C7.3, C7.4, C7.5_
  - [x] 9.2 Implement `components/JournalExplorer.tsx` and fill `src/index.ts`
    - _Requirements: C7.1, C7.2, C7.3, C7.4, C7.5, C8.2_

- [x] 10. Cross-cutting tests
  - [x] 10.1 Extend `tests/states.test.tsx` for all five Components
    - Empty, loading, error; error shows code and message only; Tab reach and accessible names
    - _Requirements: C8.1, C8.2, C8.6, C13.8_
  - [x] 10.2 Write `tests/source-files.test.ts`
    - No `dangerouslySetInnerHTML`, no `Authorization`, no `next` import, no file over 280 lines, no secret-looking value
    - _Requirements: C1.4, C2.3, C12.2, C12.3, C12.5, C13.9_

- [x] 11. Visual design pass
  - [x] 11.1 Review every state of every Component in light and dark at 320 px and desktop width
    - Use a throwaway local page that is not committed; delete it afterwards
    - Record the findings and any fixes as notes under this task
    - _Requirements: C9.5_
    - Notes (static review; NOT visually verified, no headless browser was available, so no throwaway page was created):
      - Finding: components emit `status-ok` and `status-pending` (AnchorBadge, ProofPath, TamperAlarm) but the stylesheet only defined `status-success` and `status-neutral`, so verified, confirmed, pending and "History matches" text had no state colour. Fix: added `.status-ok` and `.status-pending` as selectors alongside the existing rules in `src/styles.ts`.
      - Finding: revision rows had a dashed or solid `li` border plus the inner button's own border, giving a double border, and the superseded and current borders were square against the button's rounded corners. Fix: `.rows button` border is transparent and `.current,.superseded` take the medium radius and wrap long text.
      - Reviewed with no change: token contrast pairs and the superseded-row opacity contrast (covered by tests/tokens.test.ts), colour never being the only signal (icon and text accompany every status), wrapping of `.hex` at 320 px, 40 px minimum button height, focus ring, and reduced motion.
      - Still to check by eye: dark and light rendering at 320 px and desktop width.

- [x] 12. Small fixes
  - [x] 12.1 Edit the `.env.example` check in `skeleton/crates/kyrbeis-api/tests/config.rs`
    - Add `KYRBEIS_API_ADDR`, array length 10
    - _Requirements: C11.2_
  - [x] 12.2 Add `KYRBEIS_API_ADDR=` to `.env.example`, then run the config nextest target once
    - _Requirements: C11.1_
  - [x] 12.3 Change "API on Fly.io" to "API on Render" in `.kiro/steering/tech.md`
    - _Requirements: C10.1_

- [x] 13. Final checks
  - Do NOT start automatically; run only after the user has read the report.
  - Run the workspace tests and typecheck for all packages, and the kyrbeis-api config nextest target
  - Check line counts of Kit files against C12.3
  - `git diff` on protected paths: every Rust crate except the `config.rs` check, `skeleton/vectors`, `skeleton/packages/hash`, `.kiro/agents`
  - Grep that no secret value appears in the changes
  - Invoke the Reviewer agent
  - _Requirements: C12.3, C12.4, C12.5_
  - Result: workspace tests pass (hash 799, console-kit 205), both tsconfigs typecheck clean, config nextest 8/8. `tests/states.test.tsx` was 369 lines, so it is split into `views.test.tsx` and `component-states.test.tsx` with shared checks in `tests/support/states.ts`; every Kit file is now at most 260 lines. Protected paths unchanged except the allowed `config.rs` check. No secret-looking values found.

## Notes

- Tests are required, not optional, so none carry `*`.
- Task 11 produces notes only; no code is committed for it.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["2.1"] },
    { "id": 3, "tasks": ["2.2"] },
    { "id": 4, "tasks": ["3.1"] },
    { "id": 5, "tasks": ["3.2"] },
    { "id": 6, "tasks": ["4.1"] },
    { "id": 7, "tasks": ["4.2"] },
    { "id": 8, "tasks": ["5.1", "5.2"] },
    { "id": 9, "tasks": ["5.3"] },
    { "id": 10, "tasks": ["6.1"] },
    { "id": 11, "tasks": ["6.2"] },
    { "id": 12, "tasks": ["7.1"] },
    { "id": 13, "tasks": ["7.2"] },
    { "id": 14, "tasks": ["8.1"] },
    { "id": 15, "tasks": ["8.2"] },
    { "id": 16, "tasks": ["9.1"] },
    { "id": 17, "tasks": ["9.2"] },
    { "id": 18, "tasks": ["10.1", "10.2"] },
    { "id": 19, "tasks": ["11.1"] },
    { "id": 20, "tasks": ["12.1"] },
    { "id": 21, "tasks": ["12.2"] },
    { "id": 22, "tasks": ["12.3"] }
  ]
}
```
