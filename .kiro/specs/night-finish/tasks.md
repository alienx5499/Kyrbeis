# Implementation Plan: Night Finish

## Overview

Eleven items in two groups. Group 1 (live review): N4, N5, N6, N7, N8, N9, N11. Group 2: N1, N2, N3, N10. Each item has three steps: (a) write the named test(s) and run once to see them fail for the stated reason, recording the failing line; (b) change code; (c) one passing run of the same target. Paths: `K` = `skeleton/packages/console-kit/src`, `AW` = `apps/agent-witness/web/src`, `IT` = `apps/invoice-trail/web/src`.

## Rules for every task

- Run the narrowest target only: `pnpm --filter <package> exec vitest run <file> -t "<test name>"`. Packages: `@kyrbeis/console-kit`, `@kyrbeis/agent-witness-web`, `@kyrbeis/invoice-trail-web`, `@kyrbeis/site-web`.
- Never start a second test run while one is running. Leave no background job. Do not commit.
- Do not re-run a suite that is already green. Each test file carries a `// proves <id>` comment. No mocks that return the expected answer.
- Keep every file at most 280 lines, no em dashes in UI text, only Kyrbeis colours.
- Keep a running report per item: test names, failing line seen first, now passing, departures from the design.

## Tasks

- [x] 1. N4 Header logo
  - [x] 1.1 Write `header_uses_crisp_mark_at_36px` in the Kit and run once
    - Expect failure because the header renders no `header-mark.png` and `header-mark-ink.png` pair at height 36.
    - Record the first failing line.
    - _Requirements: N4.1, N4.2_
  - [x] 1.2 Change the code
    - Copy both PNGs into each app's `public/`. Edit `K/header/SiteHeader.tsx` (two `<img>` at height 36) and `K/css/header.ts` (one shown per `[data-theme]`, brand text one step larger).
    - _Requirements: N4.1, N4.2_
  - [x] 1.3 Run the same target once, expect pass
    - Record the result and any departure from the design.
    - _Requirements: N4.1, N4.2_

- [x] 2. N5 Session chips
  - [x] 2.1 Write `chip_label_shows_own_range_and_count`, `selected_chip_contrast_dark`, `phone_shows_four_chips` (Agent Witness) and run once
    - Expect failure because `chipLabel` is missing, the selected contrast is under 4.5, and the phone shows more than 4 chips with no "show older" button.
    - Record the first failing line of each test.
    - _Requirements: N5.1, N5.2, N5.3_
  - [x] 2.2 Change the code
    - Add pure `chipLabel(first, last, count)` in `AW/lib/sessions.ts`. Edit `SessionChips.tsx`, `useHome.ts` (4 visible on Phone, "show older" button), `K/shapes/Chip.tsx`, `K/css/shapes.ts` (paper text on amber when selected, dark).
    - _Requirements: N5.1, N5.2, N5.3_
  - [x] 2.3 Run the same target once, expect pass
    - Record the result and any departure.
    - _Requirements: N5.1, N5.2, N5.3_

- [x] 3. N6 Action list
  - [x] 3.1 Write `action_rows_are_light`, `twenty_per_page_then_show_more`, `narrow_row_stacks_time` (Agent Witness) and run once
    - Expect failure because rows carry a card class, all rows show at once with no "show more", and no stacking or word-boundary wrap rule exists.
    - Record the first failing line of each test.
    - _Requirements: N6.1, N6.2, N6.3_
  - [x] 3.2 Change the code
    - Edit `AW/components/home/ActionList.tsx`: flat `li`, dashed hairline, page size 20 constant in `AW/lib/limit.ts`, "show more" adds 20, time under the name at 390 px, `overflow-wrap: break-word`, `word-break: normal`. Put row CSS in a new small file if a file nears 280 lines.
    - _Requirements: N6.1, N6.2, N6.3_
  - [x] 3.3 Run the same target once, expect pass
    - Record the result and any departure.
    - _Requirements: N6.1, N6.2, N6.3_

- [x] 4. N7 Before the first seal
  - [x] 4.1 Write `proof_note_before_first_digest` (Agent Witness) and run once
    - Expect failure because with no digest the page shows the proof and anchor boxes, not the note.
    - Record the first failing line.
    - _Requirements: N7.1, N7.2_
  - [x] 4.2 Change the code
    - Edit `AW/components/home/ProofSection.tsx` (note "The first seal is on its way; digests are made every few minutes." in place of both boxes) and `K/css/proof.ts` (grid `align-items: stretch` for equal heights).
    - _Requirements: N7.1, N7.2_
  - [x] 4.3 Run the same target once, expect pass
    - Record the result and any departure.
    - _Requirements: N7.1, N7.2_

- [x] 5. N8 Invoice list
  - [x] 5.1 Write `invoice_rows_compact_and_aligned` (Invoice Trail) and run once
    - Expect failure because rows are not in number, date, buyer, total, status columns and the total cell has no mono or right-align class.
    - Record the first failing line.
    - _Requirements: N8.1, N8.2_
  - [x] 5.2 Change the code
    - Edit `IT/components/InvoiceList.tsx` only. Leave `FySwitch.tsx` as is.
    - _Requirements: N8.1, N8.2_
  - [x] 5.3 Run the same target once, expect pass
    - Record the result and any departure.
    - _Requirements: N8.1, N8.2_

- [x] 6. N9 One theme button
  - [x] 6.1 Write `theme_button_cycles_three_states`, `theme_button_accessible_name`, `theme_storage_key_unchanged` and Property 2 (`nextTheme` cycle, 256 runs, `// proves N9.2`) in the Kit and run once
    - Expect failure because `nextTheme` and `themeLabel` do not exist and `ThemeSwitch` still renders three chips. `theme_storage_key_unchanged` may already pass; note it.
    - Record the first failing line of each failing test.
    - **Property 2: Theme cycle returns to start**
    - **Validates: Requirements N9.2, N9.3**
    - _Requirements: N9.1, N9.2, N9.3, N9.4, N9.5_
  - [x] 6.2 Change the code
    - Add `K/theme/cycle.ts` and `K/shapes/ThemeIcons.tsx` (sun, moon, half-moon SVG). Turn `K/theme/ThemeSwitch.tsx` into one button with `aria-label` and `title` "Theme: dark. Switch to auto". Leave `storage.ts` and `boot.ts` unchanged. Check both mounts in each `AppHeader.tsx` (bar and phone menu).
    - _Requirements: N9.1, N9.2, N9.3, N9.4, N9.5_
  - [x] 6.3 Run the same target once, expect pass
    - Record the result and any departure.
    - _Requirements: N9.1, N9.2, N9.3, N9.4, N9.5_

- [x] 7. N11 Footer
  - [x] 7.1 Write `footer_on_every_app`, `footer_links_resolve` and run once
    - Expect failure because `Footer` is not exported from the Kit and no app layout renders it. Run each app's test one at a time.
    - Record the first failing line of each test.
    - _Requirements: N11.1, N11.2_
  - [x] 7.2 Change the code
    - Add `K/footer/Footer.tsx` and `K/css/footer.ts`, export from `K/index.ts`, join CSS in `K/styles.ts`. Mount after `children` in each app's `layout.tsx` (site, Agent Witness, Invoice Trail). Links: Kyrbeis, how it works, `https://github.com/alienx5499/Kyrbeis`.
    - _Requirements: N11.1, N11.2_
  - [x] 7.3 Run the same targets once, expect pass
    - Record the result and any departure.
    - _Requirements: N11.1, N11.2_

- [x] 8. Group 1 suites (live review: N4 to N11)
  - [x] 8.1 Run each touched package's full suite once, one after another
    - Order: `@kyrbeis/console-kit`, `@kyrbeis/agent-witness-web`, `@kyrbeis/invoice-trail-web`, `@kyrbeis/site-web`. Command: `pnpm --filter <package> test`. Fix only failures caused by this group, then re-run that one suite once.
    - _Requirements: N4.1, N5.1, N6.1, N7.1, N8.1, N9.1, N11.1, NF.3, NF.4_

- [x] 9. N1 Loader
  - [x] 9.1 Write `loader_stops_on_exact_logo`, `loader_reduced_motion_has_no_animation` and Property 1 (`loaderModel` ends on the Static_Logo, 256 runs, `// proves N1.2`) in the Kit and run once
    - Expect failure because `loaderModel` and `Loader` do not exist.
    - Record the first failing line of each test.
    - **Property 1: Loader ends on the static logo**
    - **Validates: Requirements N1.2, N1.3**
    - _Requirements: N1.1, N1.2, N1.3, N1.4, N1.5, NF.5_
  - [x] 9.2 Change the code
    - Add `K/loader/loaderModel.ts`, `K/loader/Loader.tsx`, `K/css/loader.ts`. Copy the five Layer_Files from `assets/logo/layers` to each app's `public/logo/`. Stop on `animationiteration` once ready, show "Record sealed.", then unmount. Reduced motion: static layers, no animation. Mount in each `layout.tsx` with `pending` from the first load.
    - _Requirements: N1.1, N1.2, N1.3, N1.4, N1.5, NF.5_
  - [x] 9.3 Run the same target once, expect pass
    - Record the result and any departure.
    - _Requirements: N1.1, N1.2, N1.3, N1.4, N1.5_

- [x] 10. N2 Halloween layer
  - [x] 10.1 Write `halloween_layer_is_decorative`, `cursor_bat_only_on_fine_pointer`, `halloween_off_with_reduced_motion` in the Kit and run once
    - Expect failure because `Halloween` does not exist.
    - Record the first failing line of each test.
    - _Requirements: N2.1, N2.2, N2.3, N2.4, N2.5_
  - [x] 10.2 Change the code
    - Add `K/halloween/Halloween.tsx`, `K/halloween/useBat.ts`, `K/css/halloween.ts`. Root is `aria-hidden`, `pointer-events: none`, fixed, no focusable child. Bat only when `(pointer: fine)` matches; render null under reduced motion. Mount in each `layout.tsx`.
    - _Requirements: N2.1, N2.2, N2.3, N2.4, N2.5, NF.5_
  - [x] 10.3 Run the same target once, expect pass
    - Record the result and any departure.
    - _Requirements: N2.1, N2.2, N2.3, N2.4, N2.5_

- [x] 11. N3 Sharp images
  - [x] 11.1 Write `every_image_has_sizes_and_quality_95`, `next_config_allows_quality_95` in each app and run once per app, one after another
    - Expect failure because `ArtImage` has no `quality={95}` and `next.config` lists no 95 in `images.qualities`.
    - Record the first failing line per app.
    - _Requirements: N3.1, N3.2, N3.3_
  - [x] 11.2 Change the code
    - Re-copy the q95 masters from `assets/web/*.webp` into each app's `public/`. Set `quality={95}` and a required `sizes` prop in each `ArtImage.tsx`, fix callers without `sizes`, set `images: { qualities: [75, 95] }` in each `next.config.ts`.
    - _Requirements: N3.1, N3.2, N3.3_
  - [x] 11.3 Run the same targets once, expect pass
    - Record the result and any departure.
    - _Requirements: N3.1, N3.2, N3.3_

- [x] 12. N10 Plates inside the gutter
  - [x] 12.1 Write `plates_inside_gutter` in the Kit and run once
    - Expect failure because the phone media block lacks the reduced rotation, tape inset and `overflow-x: clip`.
    - Record the first failing line.
    - _Requirements: N10.1, N10.2_
  - [x] 12.2 Change the code
    - Edit `K/shapes/Plate.tsx`, `K/css/shapes.ts` (phone: smaller rotation, tape inset, `max-width: calc(100% - 8px)`) and `K/css/layout.ts` (`overflow-x: clip` on the page wrapper).
    - _Requirements: N10.1, N10.2_
  - [x] 12.3 Run the same target once, expect pass
    - Record the result and any departure.
    - _Requirements: N10.1, N10.2_

- [x] 13. Group 2 suites (N1, N2, N3, N10)
  - [x] 13.1 Run each touched package's full suite once, one after another
    - Order: `@kyrbeis/console-kit`, `@kyrbeis/site-web`, `@kyrbeis/agent-witness-web`, `@kyrbeis/invoice-trail-web`. Command: `pnpm --filter <package> test`. Skip a suite already green with no changes since. Fix only failures caused by this group, then re-run that one suite once.
    - _Requirements: N1.1, N2.1, N3.1, N10.1, NF.3, NF.5_

- [x] 14. Stop and report
  - Stop here. Write the per-item report: test names, failing line seen first, now passing, departures. Do not start "Final checks" until the user says so.

- [x] 15. Final checks
  - Run in order, each once: `pnpm lint`, `pnpm typecheck`, every web and console-kit suite not already green in this run, the three builds (site, Agent Witness, Invoice Trail), line counts (no file over 280 lines), secret grep over the changed files, then the Reviewer agent on the diff.
  - Fix findings, then re-run only the failing check once.
  - _Requirements: NF.1, NF.2, NF.3, NF.4, NF.5_

## Notes

- Every task is required; none is optional.
- Execution stops at task 14 with the per-item report. Task 15 is last and runs only on the user's go-ahead.
- Each wave below holds one task, so only one test run exists at a time.

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["1.3"] },
    { "id": 3, "tasks": ["2.1"] },
    { "id": 4, "tasks": ["2.2"] },
    { "id": 5, "tasks": ["2.3"] },
    { "id": 6, "tasks": ["3.1"] },
    { "id": 7, "tasks": ["3.2"] },
    { "id": 8, "tasks": ["3.3"] },
    { "id": 9, "tasks": ["4.1"] },
    { "id": 10, "tasks": ["4.2"] },
    { "id": 11, "tasks": ["4.3"] },
    { "id": 12, "tasks": ["5.1"] },
    { "id": 13, "tasks": ["5.2"] },
    { "id": 14, "tasks": ["5.3"] },
    { "id": 15, "tasks": ["6.1"] },
    { "id": 16, "tasks": ["6.2"] },
    { "id": 17, "tasks": ["6.3"] },
    { "id": 18, "tasks": ["7.1"] },
    { "id": 19, "tasks": ["7.2"] },
    { "id": 20, "tasks": ["7.3"] },
    { "id": 21, "tasks": ["8.1"] },
    { "id": 22, "tasks": ["9.1"] },
    { "id": 23, "tasks": ["9.2"] },
    { "id": 24, "tasks": ["9.3"] },
    { "id": 25, "tasks": ["10.1"] },
    { "id": 26, "tasks": ["10.2"] },
    { "id": 27, "tasks": ["10.3"] },
    { "id": 28, "tasks": ["11.1"] },
    { "id": 29, "tasks": ["11.2"] },
    { "id": 30, "tasks": ["11.3"] },
    { "id": 31, "tasks": ["12.1"] },
    { "id": 32, "tasks": ["12.2"] },
    { "id": 33, "tasks": ["12.3"] },
    { "id": 34, "tasks": ["13.1"] }
  ]
}
```
