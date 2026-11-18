# Requirements Document

## Introduction

Night Finish is the last polish pass on the three Kyrbeis web apps: fixes from live review (header mark, session chips, action list, proof note, invoice list, theme button, footer), then a real-logo loader, a Halloween layer, sharper images and a phone gutter fix. The approved mock is `agent-witness-mock-v5.html` in the research notes; it guides motion and layout and is never copied into the repository.

Scope: `skeleton/packages/console-kit`, `site/web`, `apps/agent-witness/web`, `apps/invoice-trail/web`, their tests and `public/` files, and spec task checkboxes. No Rust, no API shape change, no new runtime dependency (CSS and React only, no animation library). Public pages stay read-only; there is no login. Copy says "once confirmed" and "without being detected".

Work order: N4, N5, N6, N7, N8, N9, N11 first (live-review fixes), then N1, N2, N3, N10. If credits run low, work stops after any finished item with a report.

## Glossary

- **Kit**: the package `@kyrbeis/console-kit`.
- **Apps**: `site/web`, `apps/agent-witness/web` and `apps/invoice-trail/web`.
- **Loader**: the full-screen first-load view of N1.
- **Layer_Files**: the five logo layers (base, chisel, lines, seal, sparks) in `assets/logo/layers`.
- **Static_Logo**: the finished logo as the Kit draws it without motion.
- **Halloween_Layer**: the decorations of N2.
- **Chip**: a session chip on the Agent Witness home.
- **Plate**: a taped picture frame from web-design D4.
- **Gutter**: the 16 px page padding on phones.
- **Phone**: a viewport 640 px wide or less.
- **Theme_Button**: the single theme control of N9.
- **Footer**: the shared footer of N11.

## Requirements

### N1: Loader from the real logo

**User Story:** As a visitor, I want a short loader that draws the real logo, so that waiting feels like part of the product.

#### Acceptance Criteria

1. WHILE a page's first data load is pending, THE Loader SHALL draw the five Layer_Files in whole passes, as in the mock.
2. WHEN the first data load ends, THE Loader SHALL finish its current pass, stop on the exact Static_Logo, show "Record sealed." and then hide.
3. THE Loader SHALL be symmetric and SHALL show no image swap at the end.
4. WHILE content is already on the page, THE Loader SHALL stay hidden.
5. WHILE `prefers-reduced-motion: reduce` is set, THE Loader SHALL show the Static_Logo with no animation.

### N2: Halloween layer

**User Story:** As a visitor, I want a few playful night touches, so that the pages feel like Kiroween.

#### Acceptance Criteria

1. THE Halloween_Layer SHALL show two pumpkins that each blink at their own random interval, and one pumpkin hanging from the navbar on a rope, as in the mock.
2. WHERE the pointer is fine (`pointer: fine`), THE Halloween_Layer SHALL show a bat that follows the cursor.
3. THE Halloween_Layer SHALL be `aria-hidden`, hold no focusable element and set `pointer-events: none`.
4. THE Halloween_Layer SHALL cover no text and no control.
5. WHILE `prefers-reduced-motion: reduce` is set, THE Halloween_Layer SHALL be off.

### N3: Sharp images

**User Story:** As a visitor, I want crisp pictures on every screen, so that the art looks as drawn.

#### Acceptance Criteria

1. THE Apps SHALL use the q95 masters from `assets/web/*.webp` (2560 px wide, seal 640 px), re-copied for each image the app uses.
2. THE Apps SHALL serve every image through `next/image` with `quality={95}` and a `sizes` value.
3. THE `images.qualities` list in each app's `next.config` SHALL include 95.

### N4: Header logo

**User Story:** As a visitor, I want a sharp header mark, so that the brand looks clean.

#### Acceptance Criteria

1. THE SiteHeader SHALL show `header-mark.png` (79 by 128, transparent) at 36 px tall in the dark theme and `header-mark-ink.png` in the light theme.
2. THE SiteHeader SHALL set the brand text one step larger than before.

### N5: Session chips

**User Story:** As a visitor, I want each chip to say what it holds, so that I can pick a session.

#### Acceptance Criteria

1. THE Chip SHALL show its own first-to-last action time and action count, in the form "15 Nov 13:09-14:02 · 1,000 actions".
2. WHILE a Chip is selected in the dark theme, THE Chip SHALL show paper-colour text on amber at a contrast of at least 4.5:1.
3. WHILE the viewport is a Phone, THE home SHALL show 4 Chips and a "show older" button.

### N6: Action list

**User Story:** As a visitor, I want a light action list, so that a long session reads easily.

#### Acceptance Criteria

1. THE action list SHALL draw rows without a per-row card, separated by hairline dashed lines.
2. THE action list SHALL show 20 rows per page and a "show more" button for the next 20.
3. WHILE the viewport is 390 px wide, THE action row SHALL put the time under the tool name and SHALL wrap names only at word boundaries.

### N7: Before the first seal

**User Story:** As a visitor, I want one clear note before any digest exists, so that I do not see empty boxes.

#### Acceptance Criteria

1. WHILE no digest exists, THE home SHALL show one note, "The first seal is on its way; digests are made every few minutes.", in place of the proof and anchor boxes.
2. WHEN a digest exists, THE proof card and the anchor card SHALL have equal heights.

### N8: Invoice list

**User Story:** As a business owner, I want compact invoice rows, so that I can scan a year at a glance.

#### Acceptance Criteria

1. THE invoice list SHALL show each row with number, date, buyer, total and status in aligned columns, the total right-aligned in mono.
2. THE invoice list SHALL keep the financial-year switcher from the trust-fixes spec.

### N9: One theme button

**User Story:** As a visitor, I want one theme button, so that the header stays tidy.

#### Acceptance Criteria

1. THE Theme_Button SHALL replace the three theme chips with one hand-drawn icon button: sun for light, moon for dark, half-moon for auto.
2. WHEN the Theme_Button is activated, THE Theme_Button SHALL cycle light, dark, auto, light.
3. THE Theme_Button SHALL carry an accessible name that gives the current and the next theme, such as "Theme: dark. Switch to auto", and a tooltip with the same text.
4. THE Theme_Button SHALL keep the existing storage key and cross-tab sync, and the default SHALL stay the system theme.
5. WHILE the viewport is a Phone, THE phone menu SHALL show the same single Theme_Button.

### N10: Plates inside the gutter

**User Story:** As a phone visitor, I want no sideways scroll, so that pages hold still.

#### Acceptance Criteria

1. WHILE the viewport is a Phone, THE Plate SHALL stay inside the Gutter, rotation and tape included.
2. WHILE the viewport is 390 px wide, THE page SHALL have no horizontal scroll.

### N11: Footer

**User Story:** As a visitor, I want the same footer everywhere, so that I can always find the source.

#### Acceptance Criteria

1. THE Kit SHALL export the Footer, and every page of the three Apps SHALL show it.
2. THE Footer SHALL link to Kyrbeis, how it works, and the source at `https://github.com/alienx5499/Kyrbeis`.

### NF: Rules for all items

**User Story:** As a maintainer, I want the shared rules stated once, so that every item stays consistent.

#### Acceptance Criteria

1. THE Apps and the Kit SHALL use only the Kyrbeis colours: limestone #e4e5e3, ink #14161c, amber and scar red, and SHALL keep the dark mode.
2. THE UI text SHALL contain no em dashes and SHALL use the plain words of `.kiro/steering/language.md`.
3. THE work SHALL keep every file at most 280 lines.
4. THE Apps SHALL make every interactive element keyboard reachable with a visible focus ring.
5. THE Loader and the Halloween_Layer SHALL cause no layout shift.

### Tests

Each test is written first, run once to see it fail for the stated reason, then made to pass. Visual items get a behaviour test (markup, class, attribute or accessible name), not a snapshot. Each test names its requirement id in a `// proves` comment.

| Test | Proves |
| --- | --- |
| `header_uses_crisp_mark_at_36px` | N4 |
| `chip_label_shows_own_range_and_count`, `selected_chip_contrast_dark`, `phone_shows_four_chips` | N5 |
| `action_rows_are_light`, `twenty_per_page_then_show_more`, `narrow_row_stacks_time` | N6 |
| `proof_note_before_first_digest` | N7 |
| `invoice_rows_compact_and_aligned` | N8 |
| `theme_button_cycles_three_states`, `theme_button_accessible_name`, `theme_storage_key_unchanged` | N9 |
| `footer_on_every_app`, `footer_links_resolve` | N11 |
| `loader_stops_on_exact_logo`, `loader_reduced_motion_has_no_animation` | N1 |
| `halloween_layer_is_decorative`, `cursor_bat_only_on_fine_pointer`, `halloween_off_with_reduced_motion` | N2 |
| `every_image_has_sizes_and_quality_95`, `next_config_allows_quality_95` | N3 |
| `plates_inside_gutter` | N10 |
