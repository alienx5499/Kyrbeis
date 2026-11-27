# Design Document: Console Kit

## Overview

`@kyrbeis/console-kit` (`skeleton/packages/console-kit`) is a React 19 component library. A read-only client (`api.ts`) calls public GET routes of `kyrbeis-api`; five Components render the answers; `ProofPath` recomputes inclusion proofs in the browser with `@kyrbeis/hash`. Rules live in `requirements.md` (C1..C13); this document says how and cites ids.

The Kit follows `@kyrbeis/hash`: `exports` points at `src/index.ts`, no build step, import specifiers end in `.js`, `tsconfig` with `strict`, `noUncheckedIndexedAccess`, `NodeNext`. Differences: `jsx: "react-jsx"`, `lib: ["ES2022","DOM"]`. Nothing imports Next.js (C12.2); the apps own routing.

### Decisions

| ID | Decision | Reason |
|----|----------|--------|
| D1 | Hand-written types in `api-types.ts`, no code generation. | Eight small shapes (C1.5). A comment above each type names its Rust file in `kyrbeis-api/src/json`. |
| D2 | `createApiClient(baseUrl, fetchImpl = globalThis.fetch)`. | Tests inject a fake fetch (C13.7); the URL is an argument only (C1.3). |
| D3 | Styling by CSS variables from `tokens.ts` on a wrapper element, one stylesheet string. | No CSS-in-JS dependency, works in jsdom, no Next.js CSS rules. |
| D4 | Loading uses one small `useEffect` hook with a cancel flag, no data library. | Covers all parts (C8.1). |

## Architecture

```mermaid
flowchart LR
  API[kyrbeis-api GET routes] --> AC[api.ts]
  AC --> JE[JournalExplorer]
  JE --> RH[RevisionHistory]
  JE --> PP[ProofPath]
  JE --> AB[AnchorBadge]
  JE --> TA[TamperAlarm]
  PP --> H["@kyrbeis/hash"]
```

Only JournalExplorer holds an `ApiClient`; the other four take props, so they test without fetch.

### Package layout

```
skeleton/packages/console-kit/
  package.json  tsconfig.json  vitest.config.ts
  src/
    index.ts            public exports only
    api.ts              createApiClient, ApiError, FIXED_ERROR
    api-types.ts        response types
    tokens.ts           light and dark tokens, tokensToCss
    theme.tsx           ThemeScope
    styles.ts           stylesheet string built from tokens
    lib/hex.ts          isHex64, safeFromHex
    lib/links.ts        blockUrl(hash): string | null
    lib/useResource.ts  data hook
    lib/mismatch.ts     name the failed part of a proof
    lib/liveRegion.tsx  LiveRegion
    views/StateViews.tsx  EmptyView, LoadingView, ErrorView
    views/HexValue.tsx    monospace hex plus named copy button
    components/JournalExplorer.tsx  RevisionHistory.tsx  ProofPath.tsx
    components/AnchorBadge.tsx      TamperAlarm.tsx
    components/findings.ts          one sentence per Finding_Kind
  tests/
    support/{vectors,fakeFetch,flip}.ts   tsconfig.json   regressions/
    api  proof-path  proof-path-property  anchor-badge  revision-history
    tamper-alarm  explorer  states  source-files  tokens   (*.test.ts[x])
```

One Component per file; helpers live in `lib/` and `findings.ts` so each file stays within 280 lines (C12.3). `package.json`: name `@kyrbeis/console-kit`, `type: module`, scripts `test` (`vitest run`) and `typecheck` (`tsc --noEmit`), dependency `@kyrbeis/hash: workspace:*`, `react` and `react-dom` as peer and dev, dev `vitest`, `@testing-library/react`, `jsdom`, `fast-check`, `typescript`, `@types/react` (C12.1, C12.2). `vitest.config.ts`: `environment: "jsdom"`, include `tests/**/*.test.{ts,tsx}`.

## Components and Interfaces

### Client (`api.ts`, `api-types.ts`)

```ts
export class ApiError { constructor(readonly code: string, readonly message: string) {} }
export const FIXED_ERROR = new ApiError("network", "The night crew can't reach the ledger right now. Try again in a minute.");
export interface ApiClient {
  document(l: string, table: string, id: string): Promise<RevisionJson>;
  history(l: string, table: string, id: string): Promise<RevisionJson[]>;
  digests(l: string): Promise<DigestJson[]>;
  inclusionProof(l: string, seq: number, digestId: string): Promise<InclusionJson>;
  consistencyProof(l: string, from: string, to: string): Promise<ConsistencyJson>;
  anchor(l: string, digestId: string): Promise<AnchorJson>;
  verify(l: string): Promise<ReportJson>;
  health(): Promise<{ status: string }>;
}
export function createApiClient(baseUrl: string, fetchImpl?: typeof fetch): ApiClient;
```

Paths, from `routes/table.rs` (C1.1): `/ledgers/{l}/documents/{t}/{id}`, `.../history`, `/ledgers/{l}/digests`, `/ledgers/{l}/proofs/inclusion?seq=&digest=`, `/ledgers/{l}/proofs/consistency?from=&to=`, `/ledgers/{l}/anchors/{digest_id}`, `/ledgers/{l}/verify`, `/health`. Segments and query values go through `encodeURIComponent`.

One private `get<T>(path)` calls `fetchImpl(url, { method: "GET" })` with no `headers` option, so no credential header can exist (C1.2). On a non-2xx reply with a JSON body whose `error` and `message` are strings it throws `new ApiError(error, message)` and copies nothing else (C2.1). A rejected fetch, a non-JSON body, or any other error shape throws `FIXED_ERROR` (C2.2).

Types mirror `json/*.rs` field for field, hashes as hex strings (C1.5):

```ts
DigestJson    { id; tip_seq; tree_size; root; issued_at: string }   // numbers for the u64 fields
InclusionJson { leaf_index; tree_size: number; leaf_hash: string; path: string[] }
ConsistencyJson { old_size; new_size: number; path: string[] }
RevisionJson  { seq; table; document_id; version; deleted; superseded; leaf_hash;
                canonical: ({ meta?: { actor: string; reason: string | null; at: string } } & Record<string, unknown>) | null }
AnchorBase    { digest_id; ledger; root: string; version; attempts; requested_at: number; submitted_at: number | null }
AnchorJson  = AnchorBase & { state: "requested" | "pending" | "failed" }
            | AnchorBase & { state: "confirmed"; bitcoin_height: number; bitcoin_block_hash: string; proof_hex: string }
FindingJson   = eight variants tagged by "kind", exactly as report.rs
IncompleteJson{ digest_id; bitcoin_height; reason: "headers_disagree" | "headers_unavailable" | "header_not_found" }
ReportJson    { findings; incomplete; truncated; clean; complete }
```

The union makes the three confirmed-only fields exist only when `state` is `"confirmed"` (C5.1). `TamperAlarm` accepts `{ kind: string }` findings at its edge and narrows by `kind`, because the wire may carry a kind the Kit does not know (C6.4). `canonical` is `null` when stored bytes are not JSON; rows then show "unknown" for meta fields.

### Hash package signatures used

`verifyInclusion(leaf: Uint8Array, proof: { leaf_index; tree_size; path: Uint8Array[] }, root: Uint8Array): Promise<boolean>` (resolves false on any malformed input, never rejects); `fromHex(hex): Uint8Array` (throws on odd length or bad character); `toHex(bytes): string` (lowercase); `leafHash(input: Uint8Array): Promise<Uint8Array>` (hashes with the leaf prefix).

### ProofPath: verification flow

Props: `{ revision; proof; digest }`. A `useEffect` keyed on them, with a cancel flag, ends in `checking`, `verified` or `failed(part)`. Steps, first failure wins:

1. Format (C3.5): `isHex64` on `revision.leaf_hash`, `proof.leaf_hash`, each path node, `digest.root`. A miss fails naming leaf, path node or root, before any decoding; `safeFromHex` wraps `fromHex` in try/catch as a second guard.
2. Leaf match (C3.4): `revision.leaf_hash` vs `proof.leaf_hash` (lowercase) differ, so fail naming the leaf.
3. Decode with `fromHex`: leaf from `proof.leaf_hash`, root from `digest.root`, path nodes.
4. Size (C3.2): `proof.tree_size !== digest.tree_size` fails naming the root.
5. `await verifyInclusion(leaf, { leaf_index, tree_size, path }, root)` (C3.1). A throw counts as false (C3.3).
6. `true` shows "Verified in your browser" (C3.2). `false` shows the failed state; `lib/mismatch.ts` names the leaf or malformed node when steps 1 and 2 can show it, otherwise the root, since the hash package cannot say which path node was wrong and the computed root is what failed to match (C3.3).

No server "valid" flag exists in the types or is read (C3.6). Leaf, path nodes and root render as `HexValue` (C3.6, C8.6) using `toHex` of the decoded bytes. The result sits in a `LiveRegion` (C8.3). `leafHash` is not called in `src`: the stored `leaf_hash` is the leaf, and C3 needs only the inclusion check. Tests use `leafHash` (see Testing Strategy).

### States and the data hook (C8.1)

`useResource(load, deps)` returns `loading`, `ready(data)` or `error(ApiError)`; any caught value that is not an `ApiError` becomes `FIXED_ERROR`, so `ErrorView` can show only `code` and `message`. `StateViews.tsx` exports `LoadingView` (`role="status"`), `EmptyView(message)`, `ErrorView(error)`.

| Component | Empty | Loading | Error |
|-----------|-------|---------|-------|
| JournalExplorer | no digests | its digests hook | per-part `ErrorView`; other parts stay usable (C7.5) |
| RevisionHistory | no revisions | `loading` prop | `error` prop |
| ProofPath | no proof props | `checking` | failed state, or `error` prop for a failed fetch |
| AnchorBadge | no anchor | `loading` prop | `error` prop |
| TamperAlarm | no report | `loading` prop | `error` prop |

The four prop-driven Components take optional `loading` and `error` props; JournalExplorer owns one hook per part (digests, history, proof, anchor, report) and passes each part's state down.

### JournalExplorer (C7)

Digest list from `digests`; a form (native `input`, `button`) for table and document id, then `history`; picking a revision calls `inclusionProof(ledger, rev.seq, digestId)` with `digestId` defaulting to the newest digest whose `tree_size > seq` (changeable in a `select`), then `anchor(digestId)`; `verify` feeds TamperAlarm. Native controls give keyboard reach (C8.2). Links come only from `lib/links.ts`: `https://mempool.space/block/<hash>` for a 64-hex hash, else `null` and plain text (C2.4, C5.3).

### Other components

- RevisionHistory (C4): sort by `version` descending. Each row is a `<button>` in an `<li>`; superseded rows get class `superseded`, the current row `current`; deleted rows get a "Deleted" label with icon; click or Enter calls `onSelect` (C4.5).
- AnchorBadge (C5): pure `anchorView(anchor)` returns `{ tone, text, href }`. Confirmed needs `Number.isSafeInteger(bitcoin_height)` and `isHex64(bitcoin_block_hash)`, else tone failed. "Confirmed" occurs only in that branch (C5.3 to C5.5).
- TamperAlarm (C6): `findings.ts` maps each kind to a sentence from its fields (C6.3); the default branch returns `Unknown finding: ${kind}` (C6.4). Incomplete reasons map to words (headers disagree, unavailable, not found). "History matches" renders only when `clean && complete && !truncated` (C6.5, C6.7); the report's `clean` alone is not trusted.

## Data Models

Beyond wire types: `ProofResult = checking | verified | failed{part, detail}`; `AnchorView = { tone: "neutral"|"success"|"failed"; text; href: string | null }`. Tokens:

```ts
interface Tokens { color: { bg; surface; text; mutedText; border; focus; success; successText;
  warning; warningText; supersededBorder: string }; space: Record<"1"|"2"|"3"|"4"|"5", string>;
  font: { body; mono: string; size: Record<"sm"|"md"|"lg"|"xl", string> }; radius: Record<"sm"|"md"|"lg", string> }
export const light: Tokens; export const dark: Tokens; export function tokensToCss(t: Tokens): string;
```

## Theme and visual design (C8, C9)

`ThemeScope({ theme?: "light"|"dark"|"system" })` sets `data-theme` on its root. `styles.ts` emits one block per theme from `tokensToCss`; `system` uses `@media (prefers-color-scheme: dark)`. Components use `var(--…)` only (C9.1).

- Reduced motion (C8.5): the only animation is the loading indicator; `@media (prefers-reduced-motion: reduce)` sets `animation: none` and `transition: none` on everything.
- Focus (C8.2): a `:focus-visible` outline from `--color-focus`; no `outline: none` in the stylesheet.
- Contrast (C8.4): `tests/tokens.test.ts` computes WCAG relative luminance and checks `text`, `mutedText`, `successText`, `warningText`, `focus` against `bg` and `surface` at 4.5:1 or more in each theme, and the superseded-row opacity blend for `text`.
- Hex (C9.2): `.hex` uses the mono font with `overflow-wrap: anywhere`. jsdom has no layout, so the test checks the rule and the class on every hex element.
- Superseded rows (C9.3): `.superseded` has opacity 0.6 and a dashed `--color-superseded-border`; `.current` is opaque with a solid border. No other decoration.
- Status (C9.4): inline SVG icon (`aria-hidden`) then words; success uses `--color-success`, failure `--color-warning`.
- Copy (C8.6): `HexValue` renders `<code class="hex">` and a button labelled "Copy {name}" (for example "Copy root"), announcing "Copied" in a LiveRegion.
- Design pass (C9.5): every state of every Component is viewed in both themes at 320 px and desktop width in a throwaway local page, never committed; the result goes in the task notes.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system. Properties bridge human-readable specifications and machine-verifiable guarantees.*

Only C3.7 varies over a large input space. C1 to C2 (fake fetch), C3.1 to C3.5 (vectors and named cases), C4 to C6 (small state maps), C8 to C9 (structure, CSS, finite tokens) get example tests; C10 and C11 are one-line edits.

### Property 1: Any single-byte change to a valid proof fails

For all valid vector inclusion proofs, all targets (the leaf, any one path node, or the root), all byte offsets and all non-zero XOR masks, ProofPath fed the changed input shows the failed state and never "Verified in your browser".

**Validates: Requirements C3.7**

## Error Handling

| Situation | Result | Req |
|-----------|--------|-----|
| JSON error body `{error, message}` | `ApiError(code, message)` only | C2.1 |
| Network failure, non-JSON, odd error body | `FIXED_ERROR` | C2.2 |
| Bad hex in proof, digest or block hash | ProofPath failed; AnchorBadge failed; no link | C3.5, C5.4, C2.4 |
| `verifyInclusion` false or throws | ProofPath failed state | C3.3 |
| Unknown finding kind | Listed as unknown | C6.4 |
| Incomplete or truncated report | Note shown, calm state withheld | C6.6, C6.7 |
| One part fails in JournalExplorer | Its error view only | C7.5 |

## Testing Strategy

Tests first: each named test is written and seen failing before its code. Property 1 runs under `fast-check` with `numRuns: 256` and the comment `// proves C3`; counterexample seeds go to `tests/regressions/`.

**Where tests live.** All in `skeleton/packages/console-kit/tests/`, outside `src`, so the word-scans of C1.4 and C2.3 (over `src`) never see test code. `source-files.test.ts` reads `src` with `node:fs`; `tests/tsconfig.json` adds Node types for tests only, so `src` stays Node-free. It asserts no `src` file contains `Authorization` or `dangerouslySetInnerHTML`, none imports `next`, none exceeds 280 lines, and none holds a secret-looking value (C1.4, C2.3, C12.2, C12.3, C12.5). The header test may use the word because it lives in `tests/`.

**Fake fetch.** `fakeFetch.ts` returns `{ fetch, calls }`, replying from a route map and recording `(url, init)`. A table test checks the eight method-to-URL pairs.

**Vectors.** `support/vectors.ts` imports `skeleton/vectors/vectors.json` with `with { type: "json" }` (as the hash package does). Each `merkle.inclusion_proofs` entry has `leaf_index`, `tree_size`, `path`, `root` but no leaf hash, so the test takes it from `merkle.leaves[leaf_index].leaf_hash` and builds `RevisionJson`, `InclusionJson` and `DigestJson` (digest root is the vector `root`). One test checks `toHex(await leafHash(utf8(leaves[i].input)))` equals `leaves[i].leaf_hash`, guarding that assumption.

| C13 | Test (file) | Covers |
|-----|-------------|--------|
| C13.1 | `proof_path_shows_verified_for_valid_proof`, one case per vector (proof-path) | C3.1, C3.2 |
| C13.2 | `proof_path_shows_failed_for_flipped_byte`, plus leaf mismatch, bad hex, size mismatch | C3.3 to C3.5 |
| C13.3 | property, 256 runs (proof-path-property) | C3.7 |
| C13.4 | `anchor_badge_pending_then_confirmed`, `anchor_badge_never_confirmed_without_height` (missing height, short or non-hex hash) | C5.2 to C5.5 |
| C13.5 | `revision_history_fades_superseded_rows` (also order, "No reason given", deletion, `onSelect`) | C4 |
| C13.6 | `tamper_alarm_names_each_finding_kind` (eight kinds plus one unknown), `tamper_alarm_clean_and_incomplete_states` | C6 |
| C13.7 | `api_client_maps_error_body` (also the three `FIXED_ERROR` cases), `api_client_never_sends_authorization` (every call is GET with no authorization header, any case) | C2.1, C2.2, C1.2 |
| C13.8 | states: each Component renders empty, loading, error; error shows only code and message | C8.1 |
| C13.9 | source-files | C2.3, C12.3 |

Further example tests: `explorer` drives JournalExplorer with the fake fetch, including one failing route leaving the others usable (C7); live-region check for ProofPath, AnchorBadge, TamperAlarm (C8.3); every control reachable by Tab with an accessible name (C8.2, C8.6); `tokens` covers C8.4, C8.5, C9.1, C9.2. Visual quality is reviewed by hand (C9.5).

## The two small fixes

- C10: in `.kiro/steering/tech.md` line 7, change "API on Fly.io" to "API on Render", matching `deploy.md`.
- C11: add `KYRBEIS_API_ADDR=` to `.env.example` and `"KYRBEIS_API_ADDR"` to `VARS` in `skeleton/crates/kyrbeis-api/tests/config.rs` (array length 9 to 10, same order as the file). Edit the test first and see it fail until the example line exists.

No other Rust file, the vectors, `skeleton/packages/hash` or `.kiro/agents` change (C12.4).
