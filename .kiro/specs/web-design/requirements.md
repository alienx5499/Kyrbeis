# Requirements Document

## Introduction

One hand-drawn look for every Kyrbeis web page: a night crew keeping records on a limestone pillar. Pages look like a sketchbook: limestone-grey paper with faint dot grain, wobbling ink outlines, handwriting headings, and pen marks that each mean one thing. Night-quarry pictures sit on pages as framed plates taped to the paper.

The look lives in `skeleton/packages/console-kit` and is shared by Agent Witness, Invoice Trail, the offline verifier and a new site app (`site/web`). The spec also fixes two bugs: the Agent Witness home takes about 30 s because it fetches every action one by one, and actions with no file path say "redacted".

Scope: `skeleton/packages/console-kit`, `apps/agent-witness/web`, `apps/invoice-trail/web`, the styles of `apps/invoice-trail/verifier/verify.html`, the new `site/web`, `pnpm-workspace.yaml` (add `site/web`), and `.env.example` (two public URL names, empty values). Nothing in `skeleton/crates`, `skeleton/vectors`, `skeleton/packages/hash`, any Rust crate or `.kiro/agents` changes. The API does not change.

Copy says "once confirmed" and "without being detected". It never claims prevention or absolute immutability.

## Glossary

- **Kit**: the package `@kyrbeis/console-kit`.
- **Look**: the tokens, fonts, marks and sketch shapes of D1 to D5.
- **Mark**: one of the four pen marks of D3 (sealed, waiting, tampered, verified).
- **Shape**: a card, button, chip, plate or step number of D4.
- **Plate**: a picture in a taped frame (D4).
- **Art_Files**: the pictures in `../assets/web/` next to the repository, copied into each app's `public/art/`.
- **Home**: the page at `/` of Agent Witness.
- **Site**: the app `site/web`.
- **Sandbox_Route**: the existing `POST /sandbox`.
- **Page_Request**: one HTTP request that a page makes to the API.
- **Short_Hash**: the first 4 and last 4 hex digits with an ellipsis; the full hash is in a title and can be copied.

## Requirements

### D1: Tokens

**User Story:** As a visitor, I want one colour set in light and dark, so that every page reads the same and stays readable.

#### Acceptance Criteria

1. THE Kit SHALL replace its tokens with the light and dark sets of the table below, keeping the `Tokens` shape so that existing callers still compile.
2. THE Kit SHALL expose each colour as a CSS variable that the light and dark themes switch.
3. THE light set SHALL be: paper #e4e5e3, paper-edge #d3d5d3, card #f4f5f4, ink #14161c, ink-soft #4a4d55, blue #2a55bd, red #b8322a (marks and borders), red-text #a82c24, amber #f0c46e, amber-soft rgba(224,164,58,.28), tape rgba(224,164,58,.55), scar-bg #f5e6e4, focus #2f5fd0.
4. THE dark set ("night shift") SHALL be: paper #14161c, paper-edge #22252d, card #1c1f26, ink #ece6d6, ink-soft #a9a49a, blue #8fb0ff, red #e0574d (marks and borders), red-text #ff9a90, amber #e0a43a, amber-soft rgba(224,164,58,.22), tape rgba(224,164,58,.45), scar-bg #3a1f1d, focus #8fb0ff.
5. THE Kit SHALL give every text and background pair at least 4.5:1 contrast for body text and 3:1 for large text and UI marks, in both themes.

### D2: Type

**User Story:** As a visitor, I want handwriting for words and a plain mono face for hashes, so that the page feels drawn but the numbers stay exact.

#### Acceptance Criteria

1. THE Kit SHALL set headings in Caveat Brush 400, body text in Kalam 400 and 700 at 18 px with line height 1.5, and hashes, sequence numbers, ids, amounts, times and block numbers in IBM Plex Mono 400 and 600 at 0.85em that wraps anywhere.
2. THE apps SHALL load the three fonts through `next/font/google` with `display: swap` and the CSS variables `--font-heading`, `--font-body` and `--font-mono`.
3. THE Kit SHALL set h1 to 2.4rem (3.1rem from 640 px wide) and h2 to 1.9rem.

### D3: One meaning per mark

**User Story:** As a visitor, I want each pen mark to mean one thing on every page, so that I can read a page at a glance.

#### Acceptance Criteria

1. THE Kit SHALL draw "sealed to Bitcoin" as an amber highlighter stroke behind the text, a band from 15% to 90% of the line height with corners 3px 8px 4px 9px.
2. THE Kit SHALL draw "pending" and the agent's own notes as blue italic text.
3. THE Kit SHALL draw "tampered" as a 3 px red line-through with the text rotated -1.5deg in the ink-soft colour.
4. THE Kit SHALL draw "verified" as a hand-drawn tick beside plain ink text.
5. THE Kit SHALL give each Mark a word for screen readers (sealed, waiting, tampered, verified), so that colour is never the only signal.
6. WHEN a page uses a Mark, THE page SHALL show a one-line Legend once.

### D4: Sketch shapes

**User Story:** As a visitor, I want boxes, buttons and pictures drawn by hand, so that the pages look like one sketchbook.

#### Acceptance Criteria

1. THE Kit SHALL draw a card with the card colour, a 2 px ink border, border-radius 255px 14px 225px 14px / 14px 225px 14px 255px, padding 16px 18px and a 3px 4px 0 shadow at 15% ink.
2. THE Kit SHALL draw a button with a 2.5 px ink border, radius 18px 6px 16px 8px / 8px 16px 6px 18px, a hard 3px 3px 0 ink shadow and a height of at least 44 px.
3. THE Kit SHALL offer the button variants primary (ink fill), secondary, danger (red border, text and shadow) and ghost (blue text, no border).
4. WHEN a button is hovered, THE button SHALL wobble by up to ±1.8deg over 0.35 s; WHILE a button is pressed, THE button SHALL move 3px 3px and lose its shadow.
5. THE Kit SHALL draw a chip with a 2 px blue border, radius 14px 4px 12px 6px / 6px 12px 4px 14px and a height of at least 36 px.
6. WHEN a chip is hovered or selected (`aria-pressed`), THE chip SHALL fill with amber; a chip that is off SHALL be dashed and soft.
7. THE Kit SHALL draw a plate with a 10 px card-coloured mat, a 2 px ink border, radius 6px 14px 8px 12px / 12px 6px 14px 8px, a 4px 5px 0 shadow at 18% ink, a rotation of -1deg (alternating +1deg), two strips of amber tape at the top corners and a short handwritten caption under the picture.
8. THE Kit SHALL draw a step number as a 38 px hand-drawn circle holding the number in the heading font.
9. THE Kit SHALL draw the paper grain as two offset radial dot layers on the body at 6% and 4% ink in 7 px and 11 px cells, with dots only and no grid lines.
10. THE Kit SHALL define every Shape in a stylesheet (a Kit stylesheet or CSS modules), not in inline style objects, so that both themes switch by CSS variables.

### D5: Motion

**User Story:** As a visitor who dislikes movement, I want almost none, so that the pages stay calm.

#### Acceptance Criteria

1. THE Kit SHALL animate only the button wobble, the button press, chip and link hover, and the proof path drawing itself once when it first appears (`stroke-dashoffset`, about 0.6 s).
2. WHILE `prefers-reduced-motion: reduce` is set, THE Kit SHALL turn off every animation and transition.
3. THE Kit SHALL run no motion on scroll.

### D6: Shared components

**User Story:** As a developer, I want the Kit components restyled and shared, so that all three apps look the same without copying code.

#### Acceptance Criteria

1. THE Kit SHALL restyle ProofPath, AnchorBadge, RevisionHistory, TamperAlarm, DigestList, JournalExplorer and the loading, empty and error views to D1 to D5, with unchanged props and behaviour.
2. THE ProofPath SHALL draw a blue dashed vertical path with one hollow blue circle per step labelled "joined on the left" or "joined on the right" with its Short_Hash, the root as an amber-filled circle with its hash highlighted, and then the verdict line.
3. THE AnchorBadge SHALL show the round wax seal picture with the Bitcoin block number in mono under it, and "waiting for a seal" in blue when no anchor is confirmed.
4. THE TamperAlarm SHALL be the one loud screen: a red-bordered card on the scar-bg colour, the changed row struck through in red with the new value beside it and the words "hash no longer fits".
5. THE Kit SHALL export the views and the components SiteHeader, Card, Button, Chip, Plate, Legend and StepNumber.
6. WHEN a hash is shown, THE Kit SHALL show its Short_Hash with the full hash in a title and copyable.

### D7: Header and theme

**User Story:** As a visitor, I want the same header on every page and a theme I can choose, so that I always know where I am.

#### Acceptance Criteria

1. THE SiteHeader SHALL be sticky, 56 px tall, on the paper colour with a 1.5 px ink bottom line.
2. THE SiteHeader SHALL show on the left the logo mark (26 px wide) and "Kyrbeis" in the heading font with the app name small beside it, and on the right the nav.
3. THE Agent Witness nav SHALL be Record, Verify, Be the DBA and Invoice Trail; the other apps SHALL show matching links.
4. THE SiteHeader SHALL underline the current page with a wavy red line.
5. WHILE the viewport is narrower than 640 px, THE SiteHeader SHALL turn the nav into a menu button.
6. THE SiteHeader SHALL offer a theme switch with light, dark and follow the system, and SHALL remember the choice in `localStorage`.
7. IF `localStorage` is blocked or throws, THEN THE theme code SHALL read and write inside try/catch and fall back to following the system.
8. WHEN a page loads, THE theme code SHALL set the theme before first paint, so that the wrong theme never flashes.
9. THE SiteHeader SHALL offer one optional named prop slot, empty by default, for later decorations.

### D8: Agent Witness home

**User Story:** As a visitor, I want the home page to tell the story and show real records, so that I understand and can check Agent Witness in one scroll.

#### Acceptance Criteria

1. THE Home SHALL show a hero with the h1 "Every move your agent made, carved in stone." (the last three words in the amber highlight), one paragraph saying that Agent Witness writes down every tool a Kiro agent uses in this repository in a ledger nobody can quietly rewrite and seals it to Bitcoin, and the blue note "Only tool names, repo paths and hashes are kept. Your code never leaves the machine."
2. THE hero SHALL show three mono stats (actions written down, sessions, last Bitcoin block), all real numbers from the API, and the agent-witness Plate on the right (below the text on phones).
3. THE hero SHALL offer one optional named prop slot, empty by default, for later decorations.
4. THE Home SHALL show section 1 "The record": the Legend, one chip per session (time and a sealed or waiting Mark, newest session selected), and a card listing the selected session's actions.
5. THE action list SHALL show for each action the sequence number, the tool in bold, the time in mono and the path in mono on its own line, with the selected action on an amber-soft row.
6. THE section SHALL offer a "Download proof bundle" button and a ghost link to all of the session's actions.
7. THE Home SHALL show section 2 "Action N holds." with the ProofPath card, the line "Your browser rebuilds the path from this action up to the top of the ledger, then checks it against the root sealed in Bitcoin. No server is trusted for the answer." and the AnchorBadge beside it.
8. THE Home SHALL show section 3 "Try to rewrite history." with the tamper Plate, the sentence "Be the database admin. Change one row on a sandbox copy, straight in Postgres, the way a real insider would.", a sample scar, the sentence "The record shows the scar at the exact line you changed, and every proof above it fails." and a danger button "Be the DBA" that opens the sandbox flow (D14).
9. THE Home SHALL be at most 1080 px wide, with hero and section 2 in two columns from 900 px and one column below.

### D9: Load fix

**User Story:** As a visitor, I want the home page to open fast, so that I do not wait 30 s for a list.

#### Acceptance Criteria

1. THE Home SHALL make a fixed number of Page_Requests at first load, with no Page_Request per action.
2. THE Home SHALL show chips for the newest 10 sessions only, with a "show older" button for the next 10.
3. THE Home SHALL load a session's actions only when its chip is chosen, in pages of at most 50, with a "show more" button for the next page.
4. THE Home SHALL make no fetch inside a list render.
5. IF the design needs more than a fixed number of Page_Requests for any page, THEN THE design SHALL say so and give the reason.

### D10: Path labels

**User Story:** As a visitor, I want a missing path labelled for what the stored data can say, so that the page never claims more than it knows.

#### Acceptance Criteria

1. THE Agent Witness web app SHALL decide every path label in one pure function that takes a path kind: a path, no file, outside the repo, or redacted.
2. WHEN the kind is no file, THE function SHALL return "no file" in the ink-soft colour; WHEN outside the repo, "outside the repo, kept only as a hash" in blue; WHEN redacted, "redacted".
3. THE web app SHALL map the stored data to a kind as the data allows today: a null path is the one missing-path case and gets one label.
4. Telling "no file" from "outside the repo" needs a Witness change and is out of scope.

### D11: Invoice Trail

**User Story:** As a business owner or a CA, I want the invoice pages in the same look, so that edits and cancellations are easy to read.

#### Acceptance Criteria

1. THE business view SHALL show a hero with the invoice-trail Plate and the h1 "Who changed this invoice?" (the last two words highlighted).
2. THE business view SHALL show the financial year's invoices in a card with number, date, buyer, total and status: issued in plain text, edited with a blue note, cancelled with a red strike and its word, and a credit note as a link.
3. THE CA view SHALL show the invoice as a paper card and then every revision as a step with a StepNumber, the editor, the reason in blue italic, the time, and the fields that changed with the old value struck in red and the new value beside it.
4. THE CA view SHALL show a ProofPath and an AnchorBadge for each revision and a "Download proof bundle" button.
5. THE views SHALL show amounts in Indian format from paisa strings, in mono.
6. THE views SHALL keep their loading, empty, error and filled states.

### D12: Offline verifier

**User Story:** As an accountant, I want the offline checker in the same look, so that it feels like the same product and still works with no network.

#### Acceptance Criteria

1. THE `verify.html` file SHALL use the same colour tokens in light and dark.
2. THE `verify.html` file SHALL use the font stack Kalam, "Comic Sans MS", cursive for text and a local mono stack for hashes, with no font download.
3. THE `verify.html` file SHALL stay one file that makes no network request.
4. THE `verify.html` file SHALL show a passed revision with the verified tick and a failed revision with the red strike and the reason.

### D13: Site home

**User Story:** As a first-time visitor, I want a front page that explains Kyrbeis and sends me to the apps, so that I can find what I need.

#### Acceptance Criteria

1. THE Site SHALL be a Next.js 16 app with the same setup and scripts as `apps/agent-witness/web`, including the webpack flags, and SHALL be listed in `pnpm-workspace.yaml`.
2. THE Site home SHALL show the hero Plate, the h1 "A record nobody can quietly rewrite.", one paragraph on what Kyrbeis is, and the "Be the DBA" danger button.
3. THE Site home SHALL show two cards, one for Agent Witness and one for Invoice Trail, each with its Plate and one line.
4. THE Site home SHALL show the how-it-works Plate with three numbered steps: write, seal to Bitcoin, verify in your browser.
5. THE Site SHALL read the app links from `NEXT_PUBLIC_AGENT_WITNESS_URL` and `NEXT_PUBLIC_INVOICE_TRAIL_URL`.
6. IF an app URL is unset, THEN THE card SHALL show "not deployed yet" and no link.
7. THE `.env.example` file SHALL list the two names with empty values, and its existing check SHALL expect them.
8. THE Site SHALL show a 404 page with the not-found Plate anchored to the bottom and the text above it.
9. THE Site hero SHALL offer one optional named prop slot, empty by default, for later decorations.

### D14: Be the DBA flow

**User Story:** As a visitor, I want to see a database change on a throwaway ledger get detected, not prevented.

#### Acceptance Criteria

1. THE flow SHALL use only existing API routes and SHALL change no Rust code.
2. WHEN the visitor starts the flow, THE flow SHALL create a sandbox through the Sandbox_Route (the server has already tampered one row) and show its rows.
3. THE flow SHALL then read `GET /ledgers/{id}/verify` and show the TamperAlarm at the row named by the findings, and every failed proof above it.
4. THE visitor SHALL NOT choose the row.

### D15: Every page

**User Story:** As a visitor on any device, I want every page usable, so that nobody is shut out.

#### Acceptance Criteria

1. THE pages SHALL work at 320 px wide with no sideways scroll, in light and dark.
2. THE pages SHALL draw loading, empty and error states in the same style: a short handwritten line, and a small Plate where it helps.
3. THE pages SHALL make every control reachable by keyboard, show a 3 px blue focus ring, and offer a skip link to the main content.
4. THE pages SHALL give every picture its width and height so that nothing jumps.
5. THE apps SHALL serve every Art_File through `next/image` with quality 90, `sizes`, width, height and alt text that says what the picture shows.
6. THE apps SHALL copy into each app's `public/art/` only the Art_Files that the app uses, without editing them, and SHALL build the favicon from the 32 px logo marks.
7. THE pages SHALL use the dark logo mark (`logo-mark-ink-*`) on the light theme and the light logo mark (`logo-mark-*`) on the dark theme.

### D16: No decoration yet

**User Story:** As a maintainer, I want decorations left for a later spec, so that this spec stays small.

#### Acceptance Criteria

1. THE Look SHALL include no Halloween clip art, emoji or extra decoration.
2. THE SiteHeader and the hero SHALL each offer the one empty named prop slot of D7 and D8.

### NFR: Rules for all of the above

**User Story:** As a maintainer, I want the structure kept, so that the work stays reviewable and fast.

#### Acceptance Criteria

1. THE Kit SHALL hold the Look and the shared components, and each app SHALL compose them and keep its own data code.
2. THE apps and the Kit SHALL use no inline style objects for the Look.
3. THE work SHALL keep every file at most 280 lines and use one-line doc comments only where the reason is not obvious.
4. THE work SHALL add no dependency beyond `next/font` and SHALL use no UI or animation library.
5. THE pages SHALL make a fixed number of Page_Requests, never one per item; fonts SHALL be self-hosted by `next/font`; nothing SHALL block first paint.
6. THE work SHALL put no secret in the repository; `.env.example` gets public URL names with empty values only.
7. THE copy SHALL use the vocabulary of `.kiro/steering/language.md` ("superseded revision" in code; "ghost" is film copy only), plain words as in `writing-style.md`, and no em dashes in UI text.

### Tests

Tests come first, task by task, in the existing test layout of each package. Each names its requirement id in a `// proves` comment.

| Test | Proves |
| --- | --- |
| `tokens_meet_contrast` (both themes) | D1 |
| `marks_have_text_labels` | D3 |
| `reduced_motion_disables_animation` | D5 |
| one render test per restyled Kit component in both themes; existing Kit tests stay green | D6 |
| `theme_switch_survives_blocked_storage` | D7 |
| `home_request_count_fixed` (10 and 10,000 actions, fake fetch) | D9 |
| `actions_paged_by_50` | D9 |
| `path_label_no_file`, `path_label_outside_repo`, `path_label_redacted` (the pure function) | D10 |
| `sessions_capped_at_ten_with_show_older` | D9 |
| `sandbox_flow_shows_alarm_at_finding_row` | D14 |
| invoice views in loading, empty, error and filled states stay green; `cancelled_invoice_shows_struck_status_with_word` | D11 |
| `verifier_has_no_network_requests` stays green | D12 |
| `site_missing_app_url_shows_not_deployed` | D13 |

## Decisions taken

The three open questions of the first draft (D14 tamper route, D10 path kinds, D9 session cap) were not answered. The safe options that need no API or Rust change were assumed: D14 as above, D10 as above, D9 with 10 chips and pages of 50. Any of them can be revisited.
