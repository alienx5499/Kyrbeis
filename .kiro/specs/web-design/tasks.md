# Implementation Plan: web-design

## Overview

Each task writes its tests first, then the code, then runs its own tests once with the narrowest target (one test file). Every task leaves the repo building. Requirement ids D1 to D16 and NFR are in `requirements.md`; file names and props are in `design.md`. Paths are relative to the repo root. KIT is `skeleton/packages/console-kit`, AW is `apps/agent-witness/web`, IT is `apps/invoice-trail/web`, SITE is `site/web`.

Each test file starts with `// proves <ids>`. Every file stays at most 280 lines. UI strings contain no em dash.

## Tasks

- [x] 1. Tokens and fonts
  - [x] 1.1 Replace the Kit tokens and base styles
    - Test first: `KIT/tests/contrast.test.ts` (`tokens_meet_contrast`, both themes, 4.5 and 3).
    - Rewrite `KIT/src/tokens.ts` with the D1 light and dark sets, old `Tokens` keys mapped, new keys added, `tokensToCss` emitting `--color-*` and the four theme blocks.
    - Add `css/base.ts` (type, links, focus ring, skip link, two-layer dot grain, page width) and make `styles.ts` join the css strings. `ThemeScope` sets no `data-theme` unless given one.
    - Rewrite existing Kit tests that assert the old tokens or default `data-theme`.
    - _Requirements: D1.1 to D1.5, D2.1, D2.3, D4.9, D4.10, NFR.2_
  - [x] 1.2 Load the three fonts in Agent Witness and Invoice Trail
    - Test first: layout test in each app renders `RootLayout` with the font stub and checks the three font variable classes.
    - Add `src/app/fonts.ts` per app (Caveat Brush, Kalam, IBM Plex Mono, `display: swap`), the `tests/support/next-font.ts` stub, the vitest alias, and the classes on `<html>`.
    - _Requirements: D2.2, NFR.4, NFR.5_

- [x] 2. Marks and shapes
  - [x] 2.1 Marks and Legend
    - Test first: `KIT/tests/marks.test.tsx` (`marks_have_text_labels`: sealed, waiting, tampered, verified each carry a screen-reader word).
    - Add `shapes/Mark.tsx`, `shapes/Legend.tsx` and `css/marks.ts` (amber highlighter band, blue italic, red 3 px strike with -1.5deg, hand-drawn tick).
    - _Requirements: D3.1 to D3.6_
  - [x] 2.2 Card, Button, Chip, Plate, StepNumber
    - Test first: `KIT/tests/shapes.test.tsx` (class names, variants, `aria-pressed`, plate caption and tilt, no `style=`).
    - Add the five shape components and `css/shapes.ts` with the D4 numbers.
    - _Requirements: D4.1 to D4.8, D4.10, NFR.2_

- [x] 3. Motion
  - [x] 3.1 Motion stylesheet
    - Test first: `KIT/tests/motion.test.ts` (`reduced_motion_disables_animation`: only the listed animations exist, the last rule is the reduce block, no scroll motion).
    - Add `css/motion.ts` (button wobble and press, chip and link hover, proof path draw with `stroke-dashoffset`) and join it last in `styles.ts`.
    - _Requirements: D5.1 to D5.3, D4.4_

- [x] 4. Shared components
  - [x] 4.1 HexValue and state views
    - Test first: extend `KIT/tests/` view tests (Short_Hash with full hash in `title`, copy button, loading, empty and error in the handwritten style, both themes).
    - Add `views/HexValue.tsx`, restyle `views/StateViews.tsx`.
    - _Requirements: D6.1, D6.6, D15.2_
  - [x] 4.2 ProofPath and AnchorBadge
    - Test first: extend the existing ProofPath and AnchorBadge tests (dashed path, left and right labels, amber root, verdict line, seal slot, "waiting for a seal").
    - Restyle both with unchanged props; add the optional `AnchorBadge.seal` slot.
    - _Requirements: D6.1 to D6.3_
  - [x] 4.3 TamperAlarm, RevisionHistory, DigestList, JournalExplorer
    - Test first: extend the four existing tests (alarm card on scar-bg, struck `expected_leaf` beside `actual_leaf`, "hash no longer fits"; the other three render in both themes).
    - Restyle the four components in place with unchanged props and behaviour.
    - _Requirements: D6.1, D6.4_
  - [x] 4.4 Export the new surface
    - Test first: an export test in `KIT/tests/` listing SiteHeader-free exports now available (Card, Button, Chip, Plate, Legend, StepNumber, Mark, HexValue, views).
    - Update `KIT/src/index.ts`.
    - _Requirements: D6.5_

- [x] 5. Header and theme
  - [x] 5.1 Theme storage, boot script and switch
    - Test first: `KIT/tests/theme.test.tsx` (`theme_switch_survives_blocked_storage`: helpers and `themeBootScript` with a throwing `localStorage`; accepts only light, dark, system).
    - Add `theme/storage.ts`, `theme/boot.ts`, `theme/ThemeSwitch.tsx`.
    - _Requirements: D7.6, D7.7, D7.8_
  - [x] 5.2 SiteHeader
    - Test first: `KIT/tests/header.test.tsx` (skip link first, sticky class, nav, current page marked, `<details>` menu, empty `decor` slot).
    - Add `header/SiteHeader.tsx` and `css/header.ts` (56 px, 1.5 px line, wavy red underline, menu under 640 px).
    - _Requirements: D7.1 to D7.5, D7.9, D15.3, D16.2_
  - [x] 5.3 Art manifest, AppHeader and layouts for Agent Witness and Invoice Trail
    - Test first: `tests/art.test.ts` in AW and IT (`art_files_exist_and_are_used`, sizes match); layout tests (boot script first in `<head>`, `#main`, favicon icons with media queries, one logo per theme).
    - Add `KIT/src/art.ts`; per app `components/ArtImage.tsx` and `components/AppHeader.tsx`; update `layout.tsx` with boot script, `suppressHydrationWarning`, `<main id="main">`.
    - Copy `logo-mark-32.png` and `logo-mark-ink-32.png` from `../assets/web/` into each app's `public/art/`, unchanged.
    - _Requirements: D7.2 to D7.4, D7.8, D15.3 to D15.7, D16.1_

- [x] 6. Path label and Home data layer
  - [x] 6.1 Path label function
    - Test first: `AW/tests/path_label.test.ts` (`path_label_no_file`, `path_label_outside_repo`, `path_label_redacted`, and a null path maps to redacted).
    - Add `lib/pathLabel.ts`; map `path: null` to kind `redacted` in `lib/translate.ts`.
    - _Requirements: D10.1 to D10.4_
  - [x] 6.2 Home loaders
    - Test first: `AW/tests/home_requests.test.ts` (`home_request_count_fixed` at 10 and 10,000 actions, at most 76; `actions_paged_by_50`; `sessions_capped_at_ten_with_show_older`, at most 21 for older; index tail taken).
    - Add `lib/limit.ts`, `lib/sessions.ts`, `lib/actions.ts`, `lib/home.ts` with the `HomeData` model; no fetch inside any render.
    - _Requirements: D9.1 to D9.5, D8.2, D8.4_
  - [x] 6.3 Route handlers and browser client
    - Test first: `AW/tests/routes.test.ts` (query validation for `/api/actions`, `/api/sessions`, `/api/action`; bad input gives a short error).
    - Add `app/api/{actions,sessions,action}/route.ts` and `lib/webFetch.ts`.
    - _Requirements: D9.3, D9.4_

- [x] 7. Home page
  - [x] 7.1 Hero and stats
    - Test first: `AW/tests/home_hero.test.tsx` (h1 text with highlighted last three words, paragraph, blue note, three mono stats, empty `decor` slot, "actions in the newest 10 sessions" when capped).
    - Copy `agent-witness.webp` into `public/art/`. Add `components/home/Hero.tsx`, `Stats.tsx`.
    - _Requirements: D8.1 to D8.3, D16.2, D15.5, D15.6_
  - [x] 7.2 Session chips and action list
    - Test first: `AW/tests/home_record.test.tsx` (10 chips with mark, newest selected, "show older", actions with seq, bold tool, mono time and path label, amber-soft selected row, "show more", download button, ghost link).
    - Add `components/home/{SessionChips,ActionList,useHome}.ts(x)` using `lib/webFetch.ts`.
    - _Requirements: D8.4 to D8.6, D9.2, D9.3, D10.2_
  - [x] 7.3 Proof section, tamper teaser and page wiring
    - Test first: `AW/tests/home_page.test.tsx` (section 2 copy and ProofPath with AnchorBadge, section 3 copy and sample scar, "Be the DBA" links to `/dba`, loading, empty and error states).
    - Copy `tamper.webp` and `seal.webp`. Add `ProofSection.tsx`, `TamperTeaser.tsx`, `HomeView.tsx`; rewrite `app/page.tsx` as the composition root with `force-dynamic`; delete the eager `loadTimeline`, `Timeline`, `SessionRow`, `ActionRow`, app `States.tsx` and their tests.
    - _Requirements: D8.7 to D8.9, D15.1, D15.2, D6.3_

- [x] 8. Invoice pages
  - [x] 8.1 Business view
    - Test first: update `IT/tests/invoice_list.test.tsx` (hero text, status variants, `cancelled_invoice_shows_struck_status_with_word`, credit note link, Indian amounts in mono, four states).
    - Copy `invoice-trail.webp`. Restyle `InvoiceList` with Kit shapes; remove inline style objects.
    - _Requirements: D11.1, D11.2, D11.5, D11.6, NFR.2_
  - [x] 8.2 CA view
    - Test first: update `IT/tests/invoice_detail.test.tsx` (paper card, StepNumber per revision, blue italic reason, struck old value beside new, ProofPath and AnchorBadge per revision, download button, four states).
    - Copy `seal.webp`. Restyle `InvoiceDetail` with Kit shapes; remove inline style objects.
    - _Requirements: D11.3 to D11.6, NFR.2_

- [x] 9. Offline verifier
  - [x] 9.1 Verifier styles
    - Test first: extend `apps/invoice-trail/verifier/tests/html.test.ts` (`verifier_tokens_match_kit` light and dark, font stack Kalam then Comic Sans MS then cursive, no `@font-face`, no URL; `verifier_has_no_network_requests` stays green; tick on pass, red strike with reason on fail).
    - Move styles to `src/style.css` with a `/*STYLE*/` marker filled by `build.mjs`; build the tick in `ui.ts`.
    - _Requirements: D12.1 to D12.4_

- [x] 10. Site app
  - [x] 10.1 Scaffold and environment names
    - Test first: `SITE/tests/env.test.ts` (`env_example_lists_site_urls`), `SITE/tests/layout.test.tsx` (fonts, boot script, skip link, `#main`, favicon).
    - Create `site/web` from the AW setup (`package.json` `@kyrbeis/site-web`, `--webpack` scripts, `next.config.ts`, `tsconfig.json`, `vitest.config.ts`, `fonts.ts`, `ArtImage`, `AppHeader`, art test); add `site/web` to `pnpm-workspace.yaml`; add the two empty `NEXT_PUBLIC_*_URL` lines to `.env.example`; copy both logo marks.
    - _Requirements: D13.1, D13.5, D13.7, D2.2, D7.3, D15.6_
  - [x] 10.2 Home page
    - Test first: `SITE/tests/site.test.tsx` (hero text and Plate, two cards, three numbered steps, `site_missing_app_url_shows_not_deployed` with no link, empty `decor` slot, "Be the DBA" target).
    - Copy `hero.webp`, `agent-witness.webp`, `invoice-trail.webp`, `how-it-works.webp`. Add `lib/appUrls.ts`, `components/{Hero,AppCard,HowItWorks}.tsx`, `app/page.tsx`.
    - _Requirements: D13.2 to D13.6, D13.9, D16.2, D15.5_
  - [x] 10.3 Not-found page
    - Test first: `SITE/tests/not_found.test.tsx` (text above, Plate anchored at the bottom).
    - Copy `not-found.webp`. Add `app/not-found.tsx`.
    - _Requirements: D13.8, D15.4_

- [x] 11. Be the DBA flow
  - [x] 11.1 Sandbox data layer
    - Test first: `AW/tests/dba_data.test.ts` (create returns only `{ id }`, rate limited and disabled give a message, rows read from the constant ids, `unknown_document` drops a row, finding row found, no finding gives report only, request count at most 7).
    - Add `lib/sandbox/{create,rows,load}.ts` and `app/api/sandbox/route.ts`, `app/api/sandbox/[id]/route.ts`.
    - _Requirements: D14.1, D14.2, D14.3_
  - [x] 11.2 Flow page
    - Test first: `AW/tests/dba_flow.test.tsx` (`sandbox_flow_shows_alarm_at_finding_row` with a fake API; the visitor has no row choice; error lines).
    - Add `app/dba/page.tsx`, `components/dba/{DbaFlow,SandboxRows}.tsx`.
    - _Requirements: D14.3, D14.4, D15.1, D15.2_

- [x] 12. Final checks
  - [x] 12.1 Final checks
    - **STOP before starting this task.** Send the user a report with: tasks done; tests per task with pass counts; anything that timed out without a result; any departure from the design; the local URLs of the three apps (Agent Witness, Invoice Trail, Site) for checking at 320 px and desktop in both themes. Start this task only after the user replies.
    - `pnpm -r test`.
    - Typecheck and build for AW, IT and SITE.
    - `cargo nextest` on the workspace, unchanged result.
    - Line counts: no file over 280 lines in KIT, AW, IT, SITE and the verifier.
    - `git diff` on `skeleton/crates`, `skeleton/vectors`, `skeleton/packages/hash`, every Rust crate and `.kiro/agents` is empty.
    - Grep that no secret value appears in the changes.
    - Grep that no em dash appears in UI strings.
    - Run the Reviewer agent over the change.
    - _Requirements: D1 to D16, NFR_

## Notes

- Run a task's tests with the narrowest target, the one new or changed test file, for example `pnpm --filter @kyrbeis/console-kit exec vitest run tests/marks.test.tsx`. Run it once.
- If a run times out (returns -1 with no output), start it once in the background, read its result, and do not run it again. Do not add "show it failing" steps.
- If a permission rule blocks a write, stop and report the path and the exact content.
- Art files are copied unchanged from `../assets/web/` and only where first used.
- No task is optional. No waiting checkpoints exist before "Final checks".

## Task Dependency Graph

```json
{
  "waves": [
    { "id": 0, "tasks": ["1.1"] },
    { "id": 1, "tasks": ["1.2"] },
    { "id": 2, "tasks": ["2.1"] },
    { "id": 3, "tasks": ["2.2"] },
    { "id": 4, "tasks": ["3.1"] },
    { "id": 5, "tasks": ["4.1"] },
    { "id": 6, "tasks": ["4.2"] },
    { "id": 7, "tasks": ["4.3"] },
    { "id": 8, "tasks": ["4.4"] },
    { "id": 9, "tasks": ["5.1"] },
    { "id": 10, "tasks": ["5.2"] },
    { "id": 11, "tasks": ["5.3"] },
    { "id": 12, "tasks": ["6.1"] },
    { "id": 13, "tasks": ["6.2"] },
    { "id": 14, "tasks": ["6.3"] },
    { "id": 15, "tasks": ["7.1"] },
    { "id": 16, "tasks": ["7.2"] },
    { "id": 17, "tasks": ["7.3"] },
    { "id": 18, "tasks": ["8.1"] },
    { "id": 19, "tasks": ["8.2"] },
    { "id": 20, "tasks": ["9.1"] },
    { "id": 21, "tasks": ["10.1"] },
    { "id": 22, "tasks": ["10.2"] },
    { "id": 23, "tasks": ["10.3"] },
    { "id": 24, "tasks": ["11.1"] },
    { "id": 25, "tasks": ["11.2"] },
    { "id": 26, "tasks": ["12.1"] }
  ]
}
```
