# Design Document

## Overview

Night Finish is a front-end polish pass. Rules live in `requirements.md`; this file only says where each item goes and how its named test checks it. Constraints that apply everywhere (NF): CSS and React only, no new runtime dependency, no Rust, no API change, every file at most 280 lines, the mock `agent-witness-mock-v5.html` is read for motion and layout and never copied. Paths below are relative to the repo root. `K` = `skeleton/packages/console-kit/src`, `AW` = `apps/agent-witness/web/src`, `IT` = `apps/invoice-trail/web/src`, `SITE` = `site/web/src`.

## Architecture

Shared behaviour goes in the Kit and is exported from `K/index.ts`. Each app only wires it in at its composition points (`app/layout.tsx`, `page.tsx`, `AppHeader.tsx`) and keeps its own data translation. Kit CSS is added as small new files under `K/css/` and joined in `K/styles.ts`, so no existing CSS file grows past the limit. Kit components take props only; they never import an app.

| Piece | Kit | Per app |
| --- | --- | --- |
| Loader (N1), Halloween (N2), Footer (N11), ThemeButton (N9), header mark (N4), Plate fix (N10) | component, CSS, tests | mount in `layout.tsx` and `AppHeader.tsx` |
| Chips, action list, proof note (N5 to N7) | none | Agent Witness only |
| Invoice list (N8) | none | Invoice Trail only |
| Images (N3) | none | each app's `ArtImage.tsx`, `next.config.ts`, `public/` |

## Components and Interfaces

Order follows the requirements work order.

**N4 Header logo.** Touch `K/header/SiteHeader.tsx`, `K/css/header.ts`. Copy `header-mark.png` and `header-mark-ink.png` into each app's `public/`; the header renders both `<img>` at `height=36` and CSS shows one per `[data-theme]`, so there is no flash. Brand text size goes up one step in `css/header.ts`. Test `header_uses_crisp_mark_at_36px` (Kit, render): asserts both sources, height 36, and the class that hides one per theme.

**N5 Chips.** Touch `AW/lib/sessions.ts` (new pure `chipLabel(first, last, count)` giving "15 Nov 13:09-14:02 · 1,000 actions"), `AW/components/home/SessionChips.tsx`, `AW/components/home/useHome.ts` (visible count 4 on Phone, with a "show older" button), `K/shapes/Chip.tsx` and `K/css/shapes.ts` (selected dark: paper text on amber). Phone is read with the existing viewport hook if present, else `matchMedia('(max-width: 640px)')` inside `useHome`. Tests: `chip_label_shows_own_range_and_count` (example on `chipLabel` plus render); `selected_chip_contrast_dark` (computes the ratio from the two token values in `K/tokens.ts` and asserts at least 4.5); `phone_shows_four_chips` (stubs `matchMedia`, counts chips and finds the button).

**N6 Action list.** Touch `AW/components/home/ActionList.tsx`, a new `AW/components/home/actionRows.css.ts` if the CSS passes the budget (else inline in Kit `css/record.ts`). Page size 20 as a constant in `AW/lib/limit.ts`; "show more" adds 20 to a local count. Row is a flat `li` with a dashed hairline; at 390 px the time moves under the name, `overflow-wrap: break-word` with `word-break: normal`. Tests: `action_rows_are_light` (no card class on rows, dashed separator class present); `twenty_per_page_then_show_more` (45 actions: 20, click, 40, click, 45, button gone); `narrow_row_stacks_time` (asserts the stacking class and the wrap rule in the style string; jsdom has no layout).

**N7 Before first seal.** Touch `AW/components/home/ProofSection.tsx`, `K/css/proof.ts` (equal card heights with grid `align-items: stretch`). With zero digests render the one note and neither box. Test `proof_note_before_first_digest`: no digests gives the exact note text and no proof or anchor card; with one digest both cards render with the shared grid class.

**N8 Invoice list.** Touch `IT/components/InvoiceList.tsx` (grid columns number, date, buyer, total, status; total right-aligned with the mono class). `FySwitch.tsx` is not touched. Test `invoice_rows_compact_and_aligned`: columns in order, total cell has the mono and right-align classes, FY switcher still rendered.

**N9 Theme button.** Touch `K/theme/ThemeSwitch.tsx` (becomes one button), new `K/theme/cycle.ts` (`nextTheme`, `themeLabel`), new `K/shapes/ThemeIcons.tsx` (three inline SVG paths). `storage.ts` and `boot.ts` stay unchanged, which keeps the key, cross-tab sync and system default. Each app's `AppHeader.tsx` already mounts `ThemeSwitch` in the bar and the phone menu; both mounts show the same button. Tests: `theme_button_cycles_three_states` (clicks, light to dark to auto to light, via storage); `theme_button_accessible_name` (name and `title` both equal "Theme: dark. Switch to auto"); `theme_storage_key_unchanged` (reads the key the old suite pins).

**N11 Footer.** New `K/footer/Footer.tsx` and `K/css/footer.ts`; export from `K/index.ts`. Mount in each app's `layout.tsx` after `children`, so every page gets it. Links: Kyrbeis (site root through the app's `nav.ts`), how it works, source URL. Tests: `footer_on_every_app` (each app's layout renders the footer landmark); `footer_links_resolve` (hrefs are the nav targets and the exact GitHub URL; the internal ones exist in `SITE/lib/nav.ts`).

**N1 Loader.** New `K/loader/Loader.tsx`, `K/loader/loaderModel.ts`, `K/css/loader.ts`. Five stacked `<img>` layers from `assets/logo/layers` copied to each app's `public/logo/`; CSS keyframes only, one pass per cycle, with `animationiteration` used to stop when `ready` is true, so the stop is always on a pass boundary. The last frame is the same stacked layers at full opacity, which is what the Static_Logo renders, so no image swap occurs. "Record sealed." shows, then the node unmounts after a short timeout. `Loader` takes `pending: boolean` from the app's first load (`useResource` state in the Kit). Hidden when content exists (`pending` false at mount). Reduced motion: `@media (prefers-reduced-motion: reduce)` removes the animation and the component renders the static layers. The box is `position: fixed; inset: 0`, so no layout shift (NF.5). Tests: `loader_stops_on_exact_logo` and `loader_reduced_motion_has_no_animation` (see properties below and a style-string check).

**N2 Halloween.** New `K/halloween/Halloween.tsx`, `K/halloween/useBat.ts`, `K/css/halloween.ts`. One root `div` with `aria-hidden`, `pointer-events: none`, `position: fixed`, no focusable child. Pumpkins blink with a random delay per pumpkin set once as a CSS variable on mount. The rope pumpkin sits inside the navbar area on the page edge, clear of text and controls. The bat renders only when `matchMedia('(pointer: fine)')` matches and moves with a `pointermove` listener writing `transform` to a ref (no state per move). Reduced motion: the component returns null when the query matches, and CSS hides it as a fallback. Tests: `halloween_layer_is_decorative`, `cursor_bat_only_on_fine_pointer`, `halloween_off_with_reduced_motion`, each with a stubbed `matchMedia`.

**N3 Sharp images.** Touch each app's `ArtImage.tsx` (`quality={95}`, required `sizes` prop), `next.config.ts` (`images: { qualities: [75, 95] }`), and `public/art/*.webp` (re-copied from `assets/web/*.webp`). Callers that lack `sizes` get one. Tests: `every_image_has_sizes_and_quality_95` (renders each `ArtImage` and greps source for bare `next/image` imports outside `ArtImage`); `next_config_allows_quality_95` (imports the config and checks the list).

**N10 Plates.** Touch `K/shapes/Plate.tsx`, `K/css/shapes.ts`. On Phone, cap rotation and tape offset so the box stays inside the 16 px gutter (`max-width: calc(100% - 8px)` plus a smaller rotation and tape inset), and set `overflow-x: clip` on the page wrapper in `css/layout.ts`. Test `plates_inside_gutter`: the phone media block in the style string holds the reduced rotation, tape inset and `overflow-x: clip` (jsdom has no layout, so the check is on the rule, plus the existing `base_path` style).

## Data Models

No stored data and no API change. New pure types only: `Theme = 'light' | 'dark' | 'auto'` (already in `storage.ts`), `LoaderPhase = 'running' | 'finishing' | 'sealed' | 'hidden'`, `ChipLabelInput = { first: string; last: string; count: number }`.

## Correctness Properties

*A property is a characteristic that holds across all valid executions. Only two items have real universal behaviour; the rest use example tests.* Both run with `fast-check` (already a Kit dev dependency), at least 256 runs, each with a `// proves` comment.

### Property 1: Loader ends on the static logo

For any sequence of `pending` changes and any pass index at which `ready` arrives, the model `loaderModel` leaves `running` only at a pass boundary, and the layer set in its final frame equals the layer set of the Static_Logo (all five layers, full opacity, same order).

**Validates: Requirements N1.2, N1.3**

### Property 2: Theme cycle returns to start

For any starting theme, `nextTheme` applied three times returns it, and applied once or twice never returns it. The label for any theme names that theme and `nextTheme` of it.

**Validates: Requirements N9.2, N9.3**

## Error Handling

The loader never blocks: if the first load fails, `pending` becomes false, the loader seals and hides, and the app shows its existing error view. If `matchMedia` is missing (old test or browser), the Halloween layer and bat render nothing and the loader shows the static logo. The theme button falls back to `auto` for an unknown stored value, as `storage.ts` does now.

## Testing Strategy

Tests come first and are run once to see them fail. Kit tests go in `skeleton/packages/console-kit/tests/`, app tests in each app's `tests/`, run with `pnpm -r test` and `pnpm lint` before any commit. Visual items get behaviour tests (markup, class, attribute, accessible name, style-string rule), never snapshots. Properties are the two above only. If credits run out, stop after a finished item and report which test names are green.
