# Design Document

## Overview

The Look lives in `skeleton/packages/console-kit` as one stylesheet, a few shape components and the restyled Kit components. Agent Witness, Invoice Trail and the new Site compose them. Requirement ids (D1 to D16, NFR) are in `requirements.md`; this document says how, not what.

Decisions taken (also in `requirements.md`): D14 uses the already tampered `POST /sandbox`; D10 labels what a null path can say; D9 shows 10 chips and pages of 50. No Rust, API or vector change.

Departures from the requirements are collected in the last section.

## Architecture

Layers follow `.kiro/steering/structure.md`:

| Layer | Where | Rule |
| --- | --- | --- |
| Core (pure, no IO) | Kit `tokens.ts`, `theme/*`, `art.ts`; app `lib/pathLabel.ts`, `lib/translate.ts` | no fetch, no React |
| Services (depend on `ApiClient`, a port) | app `lib/home.ts`, `lib/sessions.ts`, `lib/actions.ts`, `lib/sandbox/*` | queries read only; the one command (create sandbox) returns only an id |
| Adapters | Kit `createApiClient` (GET only, unchanged); app `lib/sandbox/create.ts` (the one POST); app `lib/webFetch.ts` (browser to own route handlers) | |
| Composition roots | `app/page.tsx`, `app/**/route.ts`, `app/layout.tsx` | the only files that read `process.env` and build concrete clients |

Apps reach the ledger only through the API. Client components call the app's own route handlers (`/api/...`), so the browser never needs CORS.

```mermaid
flowchart LR
  P[app/page.tsx server] -->|loadHome| S[lib/home.ts] --> C[ApiClient]
  P --> V[HomeView client]
  V -->|chip, show more| R1[/api/actions/] --> S2[lib/actions.ts] --> C
  V -->|older| R2[/api/sessions/] --> S3[lib/sessions.ts] --> C
  V -->|action| R3[/api/action/] --> S4[lib/detail.ts loadAction] --> C
```

## Components and Interfaces

### Kit layout (`skeleton/packages/console-kit/src`)

```
tokens.ts                 light, dark, Tokens, tokensToCss          (D1)
styles.ts                 joins the css/* strings, nothing else
css/base.ts               root, type, links, focus, skip link, grain  (D2, D4.9, D15)
css/marks.ts              four marks, legend                          (D3)
css/shapes.ts             card, button, chip, plate, step number      (D4)
css/header.ts             header, menu, theme switch                  (D7)
css/layout.ts             page width, hero, two-column grids          (D8.9)
css/motion.ts             wobble, press, hover, proof draw, reduced motion (D5)
theme.tsx                 ThemeScope
theme/boot.ts             THEME_KEY, themeBootScript (a string)
theme/storage.ts          readTheme, writeTheme (try/catch)
theme/ThemeSwitch.tsx     "use client"
header/SiteHeader.tsx     server-safe; the menu is a <details>
shapes/{Card,Button,Chip,Plate,Legend,StepNumber,Mark}.tsx
art.ts                    ART manifest: file, width, height, alt, per picture
views/{HexValue,StateViews}.tsx   restyled; exported from index.ts (D6.5)
components/*              restyled in place
```

Each file stays under 280 lines; the existing `source-files.test.ts` already enforces this and the no-`next`-import rule for the Kit.

### Stylesheet and CSS variables (D1, D4.10, NFR.2)

- `tokens.ts` stays the one source of colours. `Tokens` keeps its keys (`bg`, `surface`, `text`, `mutedText`, `border`, `focus`, `success`, `warning`, ...), mapped to the new palette: `bg`=paper, `surface`=card, `text`=ink, `mutedText`=ink-soft, `border`=ink, `success`=blue, `warning`=red. New keys are added (`paperEdge`, `blue`, `red`, `amber`, `amberSoft`, `tape`, `scarBg`), so existing callers compile.
- `tokensToCss` emits `--color-*` only. Fonts are not emitted: `next/font` defines `--font-heading`, `--font-body`, `--font-mono` on `<html>`, and the CSS uses `var(--font-body, "Comic Sans MS", cursive)` and a mono fallback stack.
- Variable blocks: `:root{light}`, `[data-theme="light"]{light}`, `[data-theme="dark"]{dark}`, and `@media (prefers-color-scheme: dark){:root:not([data-theme="light"]):not([data-theme="dark"]){dark}}`. The blocks work on `<html>` or on any element.
- Shapes use class names (`.kk-card`, `.kk-btn`, `.kk-btn-danger`, `.kk-chip`, `.kk-plate`, `.kk-step`, `.kk-mark-sealed`, ...) and `var(--color-*)` only. The exact radii, borders, shadows, sizes and the grain layers are the numbers of D3 and D4, written once in `css/shapes.ts` and `css/base.ts`.
- `ThemeScope` still injects `<style>{styles}</style>` (works in Next and in tests, no CSS build step). Without a `theme` prop it sets no `data-theme`, so it inherits the one on `<html>`.
- Motion (D5) lives only in `css/motion.ts`; its last rule is the `prefers-reduced-motion: reduce` block that sets `animation: none; transition: none` on everything. Proof path drawing uses `stroke-dashoffset` with `pathLength="1"`.

### Theme bootstrap (D7.6 to D7.8)

`theme/boot.ts` exports `themeBootScript`, a short string: in a try/catch it reads `localStorage["kyrbeis-theme"]`, accepts only `light`, `dark` or `system`, and sets `document.documentElement.dataset.theme` (default `system`). Each app layout renders it as the first element in `<head>`: `<script dangerouslySetInnerHTML={{ __html: themeBootScript }} />`, with `suppressHydrationWarning` on `<html>`. The script sits in the apps because the Kit's source test forbids `dangerouslySetInnerHTML` there. `ThemeSwitch` uses `theme/storage.ts`, which also wraps reads and writes in try/catch and falls back to `system`.

### next/font (D2.2)

Each of the three apps has `src/app/fonts.ts` (it must live in the app for `next/font` to analyse it):

```ts
export const heading = Caveat_Brush({ weight: "400", subsets: ["latin"], display: "swap", variable: "--font-heading" });
export const body = Kalam({ weight: ["400", "700"], subsets: ["latin"], display: "swap", variable: "--font-body" });
export const mono = IBM_Plex_Mono({ weight: ["400", "600"], subsets: ["latin"], display: "swap", variable: "--font-mono" });
```

`<html className={`${heading.variable} ${body.variable} ${mono.variable}`}>`. Each app's `vitest.config.ts` aliases `next/font/google` to a stub in `tests/support/next-font.ts`.

### Component props (D6)

Kept as they are: `ProofPath`, `AnchorBadge`, `RevisionHistory`, `TamperAlarm`, `DigestList`, `JournalExplorer`, `EmptyView`, `LoadingView`, `ErrorView`. One additive optional prop: `AnchorBadge.seal?: ReactNode` (the Kit cannot use `next/image`; without it a drawn CSS circle shows). New:

| Component | Props |
| --- | --- |
| `SiteHeader` | `app: string`, `logo: ReactNode`, `nav: {label, href}[]`, `current?: string`, `decor?: ReactNode` (empty slot, D7.9) |
| `ThemeSwitch` | none |
| `Card` | `tone?: "paper" \| "alarm"`, `children` |
| `Button` | `variant?: "primary" \| "secondary" \| "danger" \| "ghost"`, button or anchor attributes |
| `Chip` | `pressed?: boolean`, button attributes |
| `Plate` | `caption: string`, `tilt?: "left" \| "right"`, `children` (the picture) |
| `Legend` | `marks: MarkKind[]` |
| `StepNumber` | `n: number` |
| `Mark` | `kind: "sealed" \| "waiting" \| "tampered" \| "verified"`, `children` (adds the screen-reader word) |
| `HexValue` | as today; shows Short_Hash, full hash in `title`, copy button |

`ProofPath` and `AnchorBadge` follow D6.2 and D6.3 in markup and CSS only. `TamperAlarm` follows D6.4; the struck value is `expected_leaf` and the value beside it is `actual_leaf` (short hashes, full in title), because the API holds no old row value.

### Header per app (D7.4)

The Kit `SiteHeader` is server-safe; the menu is a `<details>` (no JS). `current` needs the path, so each app has `components/AppHeader.tsx` (`"use client"`, `usePathname()`, builds the logo from two `ArtImage`s, one per theme, switched by CSS, D15.7) and passes `current` down. The skip link `<a href="#main">` is the first child of `SiteHeader`; layouts render `<main id="main">`.

### Art and favicon (D15.4 to D15.7)

- `console-kit/src/art.ts` holds the manifest, with real sizes: `hero`, `agent-witness`, `invoice-trail`, `problem`, `tamper` 1920x1081; `how-it-works`, `not-found` 1920x640; `architecture` 1920x1280; `seal` 512x512; logo marks 32 and 180. Alt text says what the picture shows.
- Each app has `components/ArtImage.tsx` (about 12 lines): `<Image src={"/art/" + art.file} width height alt quality={90} sizes={sizes} />`. It is repeated in three apps because the Kit may not import `next`.
- Files are copied once with `cp` from `../assets/web/` into `public/art/` and committed unchanged. Agent Witness: `agent-witness.webp`, `tamper.webp`, `seal.webp`, `logo-mark-32.png`, `logo-mark-ink-32.png`. Invoice Trail: `invoice-trail.webp`, `seal.webp`, both 32 px marks. Site: `hero.webp`, `agent-witness.webp`, `invoice-trail.webp`, `how-it-works.webp`, `not-found.webp`, both 32 px marks. `problem`, `architecture` and the 180 px marks are not used and not copied.
- Favicon: layout `metadata.icons` lists `/art/logo-mark-ink-256.png` with `media: "(prefers-color-scheme: light)"` and `/art/logo-mark-256.png` with the dark media query, both 256 px for sharp tabs on high-density screens. Each app folder also has `favicon.ico` (16 to 256 px) and a 180 px `apple-icon.png` for tools that only ask for those. No build step.

## Pages and request plan (D9, NFR.5)

Every count below is a ceiling that does not depend on the number of actions.

| Page or event | Page_Requests | Why |
| --- | --- | --- |
| Agent Witness Home, first load | at most 76 | index 1, newest 10 session documents 10, digests 1, anchors of the distinct covering digests at most 10, first 50 actions of the newest session 50, selected action detail 4 (history, digests, inclusion proof, anchor) |
| Choose a chip | at most 54 | its first 50 actions (its session document is already loaded), plus 4 for the selected action |
| Show more actions | at most 50 | one page, no batch route exists, so one document read per action |
| Choose an action | 4 | `loadAction` as today |
| Show older sessions | at most 21 | next 10 session documents, digests 1, anchors at most 10 |
| `/actions/[id]` | 4 | `loadAction` as today |
| `/dba` | 7 | `POST /sandbox` 1, then verify 1, three row documents 3, digests 1, inclusion proof of the finding row 1 |
| Invoice Trail business view | 1 | one index document (unchanged) |
| Invoice Trail CA view | 4, then 1 per older proof opened | history, digests, newest proof, anchor (unchanged) |
| Site, `verify.html` | 0 | static |

The 50 reads per page are the floor with today's API (no batch read, D9.5). They run through the existing limiter (8 at a time), moved to `lib/limit.ts`.

### Home data flow (D8, D9)

1. `app/page.tsx` (server, `force-dynamic`) builds the client and calls `loadHome(client, ledgerId)`.
2. `loadHome` reads the index, takes the last 10 ids (assumes the index lists sessions in write order, oldest first; the test fixture proves the tail is taken), reads those session documents, reads digests once, and reads one anchor per distinct covering digest. A chip's Mark is sealed when that anchor is confirmed, otherwise waiting (a missing digest or `unknown_anchor` counts as waiting).
3. It reads the first 50 actions of the newest session and `loadAction` for the first action. No fetch happens inside a render.
4. It returns plain JSON, `HomeData`: `stats`, `chips`, `olderIds`, `selected {sessionId, actions, nextOffset}`, `detail`.
5. `HomeView` (`"use client"`, state in `components/home/useHome.ts`) calls `/api/actions?session&offset`, `/api/sessions?offset` and `/api/action?id` through `lib/webFetch.ts`. Route handlers in `app/api/*/route.ts` validate the query and are the composition roots.
6. Stats: sessions = length of the index; actions = actions counted in the loaded sessions, labelled "actions in the newest 10 sessions" when there are more; last Bitcoin block = highest confirmed `bitcoin_height` among the fetched anchors ("none yet" if none).

Home files (`apps/agent-witness/web/src`): `components/home/{HomeView,Hero,Stats,SessionChips,ActionList,ProofSection,TamperTeaser}.tsx`, `lib/{home,sessions,actions,limit,webFetch,pathLabel}.ts`. The old eager `loadTimeline`, `Timeline`, `SessionRow`, `ActionRow` and the app's `States.tsx` are removed; the Kit views are used.

### Path label (D10)

`lib/pathLabel.ts`: `type PathKind = "path" | "none" | "outside" | "redacted"` and `pathLabel(kind, path?) -> { text, tone }` (`none` gives "no file", ink-soft; `outside` gives "outside the repo, kept only as a hash", blue; `redacted` gives "redacted"). `translate.ts` maps stored data to a kind. Today the data gives two cases: a string path, and `null`. The Witness stores `null` as its `Redacted` variant, so the app maps `null` to `redacted` and **"redacted" is the only missing-path label the app can show today**. "no file" and "outside the repo" are reachable only through the function and its three tests until the Witness stores a path kind; that change is out of scope.

### Be the DBA (D14)

Route `/dba` (`app/dba/page.tsx`, client `components/dba/DbaFlow.tsx`). The Home danger button is a link to `/dba`.

1. Button "Create a sandbox" calls `POST /api/sandbox` (route handler; `lib/sandbox/create.ts` is the one POST with no credentials). It returns only `{ id }` or the API error (rate limited and disabled show their message).
2. `GET /api/sandbox/[id]` (a query) runs `loadSandbox`: verify report, the three rows, digests, and the inclusion proof of the row the first `revision_altered` finding names.
3. Rows are the documents of table `payments` in `lib/sandbox/rows.ts`, whose three ids are a constant that points at `kyrbeis-sandbox/src/domain/demo.rs`; an `unknown_document` read drops that row. Row values (party, amount in paisa) are shown as stored.
4. `SandboxRows` renders the rows; under the row matching the finding (`table`, `document_id`, `version`) it shows `TamperAlarm` (full report) and the row's `ProofPath`, which fails at the row and at every step above it, because the leaf is recomputed from the altered row. The visitor chooses nothing.

### Other pages

- **Invoice Trail** (D11): `InvoiceList` and `InvoiceDetail` keep their loaders and states; markup moves to Kit shapes (`Card`, `Mark`, `StepNumber`, `Plate`); `lib/inr.ts` stays; `layout.tsx` and `AppHeader` as above; inline style objects removed. Struck status with its word is a class, not style.
- **Site** (`site/web`, D13): copy of the Agent Witness web setup (`package.json` name `@kyrbeis/site-web`, scripts with `--webpack`, `next.config.ts` with `transpilePackages` and `extensionAlias`, `tsconfig.json`, `vitest.config.ts`); `"site/web"` added to `pnpm-workspace.yaml`. Files: `app/{layout,page,not-found,fonts}.tsx`, `components/{Hero,AppCard,HowItWorks,ArtImage,AppHeader}.tsx`, `lib/appUrls.ts` (reads the two `NEXT_PUBLIC_*` names; empty or unset gives `null`, so the card shows "not deployed yet" and no link; "Be the DBA" links to `<agent witness url>/dba` or shows the same text). `not-found.tsx` puts the text above and the `not-found` Plate at the bottom. `.env.example` gets `NEXT_PUBLIC_AGENT_WITNESS_URL=` and `NEXT_PUBLIC_INVOICE_TRAIL_URL=`.
- **`verify.html`** (D12): styles move from `template.html` to `src/style.css`; `build.mjs` reads it and replaces a `/*STYLE*/` marker, as it already does for `/*SCRIPT*/`. The file declares the same light and dark values under the `--color-*` names, `font-family: Kalam, "Comic Sans MS", cursive`, a local mono stack, no `@font-face`, no URL. The CSP stays `default-src 'none'`. A passed revision gets an inline SVG tick built in `ui.ts`; a failed one gets the red `line-through` class and its reason. A test keeps the values equal to the Kit tokens (drift guard), since the verifier must not import the Kit.

## Data Models

```ts
type PathKind = "path" | "none" | "outside" | "redacted";
interface ActionView { tool: string; path: string | null; pathKind: PathKind; at: string; status: string }
interface SessionChip { id: string; startedAt: string; stoppedAt: string | null; mark: "sealed" | "waiting"; actionIds: string[] }
interface ActionPage { actions: (ActionView & { id: string })[]; nextOffset: number | null }  // pages of 50
interface HomeData { stats: {sessions: number; actions: number; capped: boolean; lastBlock: number | null};
  chips: SessionChip[]; olderIds: string[]; selected: { sessionId: string } & ActionPage; detail: ActionDetail | null }
interface SandboxView { rows: SandboxRow[]; report: ReportJson; finding: RowRef | null; proof: InclusionJson | null; digest: DigestJson | null }
```

All are JSON-serialisable (server to client). `ActionDetail` is unchanged.

## Error Handling

- API errors: `ApiError` goes to `ErrorView` (code and message as text); a browser fetch that fails becomes `FIXED_ERROR`, as in the Kit client.
- An empty ledger or session list shows `EmptyView`; an action with a broken document shows its row as an error line, and the rest of the page still renders.
- Blocked `localStorage`: boot script and `ThemeSwitch` fall back to `system` (D7.7).
- Sandbox: rate limited, disabled or `unknown_document` show a short handwritten line; a report with no `revision_altered` finding shows the report without a row marker rather than failing.
- Missing app URL on the Site: "not deployed yet", no link (D13.6). Missing Art_File: caught by the art test, not at run time.
- `TamperAlarm` stays the only red-bordered screen; other errors use the quieter `ErrorView` style.

## Testing Strategy

Property-based testing does not apply: the work is styling, markup, page wiring and a few small pure functions that example tests cover. No Correctness Properties section is written. Tests come first, task by task; each file starts with `// proves <ids>`. Existing tests stay green except those that assert removed markup (`Timeline`, `SessionRow`, default `data-theme`), which are rewritten first.

| Test | File | Proves |
| --- | --- | --- |
| `tokens_meet_contrast` (all pairs, both themes, 4.5 and 3) | Kit `tests/contrast.test.ts` | D1 |
| `marks_have_text_labels` | Kit `tests/marks.test.tsx` | D3 |
| `reduced_motion_disables_animation` (the stylesheet ends with the reduce block; only the listed animations exist) | Kit `tests/motion.test.ts` | D5 |
| one render test per restyled component in both themes (server render, class names, no `style=`) | Kit `tests/shapes.test.tsx`, existing component tests | D6, NFR.2 |
| `theme_switch_survives_blocked_storage` (storage helpers and `themeBootScript` run with a throwing `localStorage`) | Kit `tests/theme.test.tsx` | D7 |
| `home_request_count_fixed` (fake fetch counts; 10 and 10,000 actions, both at most 76) | AW `tests/home_requests.test.ts` | D9 |
| `actions_paged_by_50` | AW `tests/home_requests.test.ts` | D9 |
| `sessions_capped_at_ten_with_show_older` (takes the index tail; older click makes at most 21 requests) | AW `tests/home_requests.test.ts` | D9 |
| `path_label_no_file`, `path_label_outside_repo`, `path_label_redacted` | AW `tests/path_label.test.ts` | D10 |
| `sandbox_flow_shows_alarm_at_finding_row` (fake API with one `revision_altered` finding) | AW `tests/dba_flow.test.tsx` | D14 |
| invoice views in four states stay green; `cancelled_invoice_shows_struck_status_with_word` | IT `tests/invoice_list.test.tsx`, `invoice_detail.test.tsx` | D11 |
| `verifier_has_no_network_requests` stays green; `verifier_tokens_match_kit` | verifier `tests/html.test.ts` | D12 |
| `site_missing_app_url_shows_not_deployed` | Site `tests/site.test.tsx` | D13 |
| `env_example_lists_site_urls` | Site `tests/env.test.ts` | D13.7 |
| `art_files_exist_and_are_used` (every `ART` file used by an app is in its `public/art/`; sizes in the manifest match) | each app `tests/art.test.ts` | D15 |

`pnpm -r test` and `pnpm -r typecheck` run all of them. Layout tests in each app render `RootLayout` with the font stub and check the boot script is first in `<head>`, the skip link and `#main` exist (D7.8, D15.3).

## Departures from the requirements

1. **D8.2 stats.** "Actions" counts the loaded newest 10 sessions and says so when older ones exist; "last Bitcoin block" is the highest among the fetched anchors. Exact totals would need reading every session.
2. **D10 / intro bug.** Actions with no file still show "redacted" until the Witness stores a path kind. D10 is met as rewritten (pure function, three tests), not as the original intro promises.
3. **D13.7.** The existing `.env.example` check is a Rust test (`kyrbeis-api/tests/config.rs`); editing it would be a Rust change. A Site test checks the two names instead.
4. **D6.4.** The struck value is the expected leaf hash and the value beside it is the actual leaf hash; the old row value is not available from the API.
5. **D14.4 wording.** "Every failed proof above it" is shown as the one `ProofPath` of the finding row, which fails at every step above the row. Row ids come from a constant tied to the sandbox demo data.
6. **Kit API.** `AnchorBadge` gains the optional `seal` slot; `ThemeScope` sets no `data-theme` unless given one; `tokensToCss` no longer emits font variables; `ThemeBoot` lives in the apps; `ArtImage` is repeated per app.
7. **Index order.** Newest 10 assumes the Witness index is written oldest first.
