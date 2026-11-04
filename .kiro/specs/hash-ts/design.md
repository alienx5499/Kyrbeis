# Design Document: Hash TypeScript Package

## Overview

`@kyrbeis/hash` translates the Rust code in `kyrbeis-hash` (`canonical.rs`, hash functions) and `kyrbeis-ledger` (`merkle/verify.rs`, roots) and adds a pnpm workspace. This document gives layout, algorithms and the Rust section each piece follows. Rules live in `requirements.md` (HTS-n) and are not repeated. The Rust designs are `.kiro/specs/hashing-kernel/design.md` (Kernel) and `.kiro/specs/merkle-proofs/design.md` (Merkle). Tests read `skeleton/vectors/vectors.json` and never write it (HTS-1.6).

### Decisions

| ID | Decision | Reason |
|----|----------|--------|
| T1 | `tsconfig` uses `lib: ["ES2022", "DOM"]` and `types: []`. | DOM types `crypto` and `TextEncoder`, so no `@types/node` is needed (HTS-1.3 allows only `typescript` and `vitest`). `types: []` keeps stray `@types/*` out, so a `node:` import in `src` fails the type check. |
| T2 | Tests load `vectors.json` with `import v from "...json" with { type: "json" }`, not `node:fs`. | Tests need no Node types either. `NodeNext` with `resolveJsonModule` supports it, and Vite parses it. |
| T3 | Size arithmetic uses plain `number` with `% 2` and `Math.floor(x / 2)`. No BigInt. | Sizes are below 2^53, so halving and parity are exact in doubles. `>>` and `&` truncate to 32 bits and are banned on sizes (HTS-6.8). BigInt would force conversions at every boundary. |
| T4 | Lone surrogates are found by a code-unit scan, with no `isWellFormed`. | One code path in Node and every browser, and `lib: ES2022` does not type `isWellFormed`. |
| T5 | `exports` points at `src/index.ts`; no build step. | HTS-1.2 has no build script. Consumers (Next.js `transpilePackages`, Vitest) compile TypeScript. |
| T6 | Import specifiers end in `.js`. | `NodeNext` requires it; TypeScript and Vite resolve them to `.ts`. |
| T7 | A value outside the `Json` type at run time (`undefined`, `bigint`, function) throws `TypeError`, not `HashError`. | HTS-2.3 closes the code list. Such values come from a caller bug, not from stored data. |

## Architecture

### File layout (`skeleton/packages/hash`)

```
package.json  tsconfig.json  vitest.config.ts
src/
  index.ts        public exports only (HTS-2.4)
  types.ts        Json, Meta, PreimageInput, InclusionProof, ConsistencyProof
  errors.ts       HashErrorCode, HashError
  bytes.ts        toHex, fromHex, concat, isHash32
  sha256.ts       sha256(bytes) through globalThis.crypto.subtle.digest
  hashes.ts       leafHash, nodeHash, emptyRoot
  merkle.ts       merkleRoot
  sizes.ts        isSize, isOdd, half, isPowerOfTwo (number arithmetic, no bit ops)
  strings.ts      text(s): well-formed scan, NFC, JSON.stringify
  numbers.ts      integerText(n): float and range checks, decimal text
  json.ts         writeJson(value): recursive writer for data
  preimage.ts     canonicalPreimage: check order, fixed field order, assembly
  verify.ts       verifyInclusion, verifyConsistency, shared guards
tests/
  support/vectors.ts    typed view of vectors.json (T2)
  support/prng.ts       mulberry32, pick, int, bytes helpers
  support/gen.ts        preimage generator, shuffleKeys, toNfd
  support/reference.ts  RFC 6962 mth/path/subproof over real leaf arrays
  support/uniform.ts    identical-leaf tree: subtree roots by size, proofs by size
  vectors.test.ts       HTS-7.1 to 7.5
  hex.test.ts           HTS-2.6 to 2.8, hash functions, merkleRoot guards
  canonical-errors.test.ts  HTS-8.1, HTS-3.7 order
  canonical-format.test.ts  HTS-8.2
  merkle-root.test.ts       merkleRoot against the stack algorithm
  verify-malformed.test.ts  HTS-8.3
  verify-valid.test.ts      valid proofs pass, every mutation fails
  verify-large.test.ts      HTS-8.4
  properties-canonical.test.ts  HTS-9.2, 9.3
  properties-verify.test.ts     HTS-9.4
```

Every file has one job; the largest, `verify.ts`, should be about 150 lines (HTS-10.5).

### Module dependencies

```mermaid
flowchart LR
    index --> preimage & hashes & merkle & verify & bytes & errors & types
    preimage --> json & strings & numbers & errors
    json --> strings & numbers & errors
    numbers --> errors
    strings --> errors
    hashes --> sha256 & bytes
    merkle --> hashes & bytes
    verify --> hashes & sizes & bytes
    sha256 --> bytes
```

`errors.ts`, `bytes.ts` and `sizes.ts` depend on nothing (HTS-10.4 holds for all of `src`).

## Components and Interfaces

### Rust-to-TypeScript map

| TypeScript piece | Rust design section | Requirements |
|------------------|---------------------|--------------|
| `preimage.ts` check order and fixed output order | Kernel: "Canonical JSON Serialization" (Algorithm Overview), "Input Validation" (Document ID Validation, Operation-Data Consistency); `canonical.rs` `canonical_preimage` | HTS-3.7, HTS-4.4 to 4.6 |
| `json.ts` key sort, duplicate check | Kernel: "UTF-16 Key Sorting: Critical Implementation Detail"; `canonical.rs` `write_object` | HTS-3.2, HTS-3.4 |
| `strings.ts` | Kernel: "NFC Normalization", "String Escape Rules" | HTS-3.3, 3.5, 3.6 |
| `numbers.ts` | Kernel: "Number Constraints" | HTS-4.1 to 4.3 |
| `errors.ts` | Kernel: "Error Handling" (Error Variants) | HTS-2.3 |
| `hashes.ts` | Kernel: "Hash Functions" (Leaf Hash, Node Hash, Empty Root) | HTS-5.2 to 5.4 |
| `merkle.ts` | Kernel: "Merkle Tree Construction (RFC 6962)"; Merkle: "Split point", "Root over a slice (MRK-1)" | HTS-5.5, 5.6 |
| `verify.ts`, `sizes.ts` | Merkle: "Verification: RFC 9162 iterative algorithms", "Why verification never panics"; `verify.rs` | HTS-6.1 to 6.8 |
| `tests/support/vectors.ts` | Merkle: "Reading `vectors.json` (decision X5)", "Vector shape" | HTS-7 |
| `gen.ts`, `prng.ts`, property tests | Merkle: "Generators", "Property test configuration"; Kernel: "Cross-Platform Verification" | HTS-9 |

### Bytes and SHA-256 (`bytes.ts`, `sha256.ts`)

- `toHex` maps each byte through `toString(16).padStart(2, "0")`. `fromHex` tests `/^(?:[0-9a-fA-F]{2})*$/` first, so odd length and bad characters both throw one `Error` before any parsing (HTS-2.6).
- `concat(...parts)` allocates one `Uint8Array` and copies. `isHash32(x)` is `x instanceof Uint8Array && x.length === 32`.
- `sha256` is one call: `new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", bytes))` (HTS-5.1). Browsers expose `crypto.subtle` only in secure contexts; the package does not work around that.

### Hashes (`hashes.ts`)

`leafHash(b) = sha256(concat([0x00], b))`, `nodeHash(l, r) = sha256(concat([0x01], l, r))` after `isHash32` checks that throw `RangeError` (HTS-2.8), `emptyRoot() = sha256(new Uint8Array(0))`. All three return promises (HTS-2.5).

### Canonical writer (`strings.ts`, `numbers.ts`, `json.ts`, `preimage.ts`)

**Leaf helpers.** `text(s)` returns the JSON text of one string:
1. scan code units; a high surrogate not followed by a low one, or a low one not preceded by a high one, throws `InvalidString` (HTS-3.6);
2. `s.normalize("NFC")` (HTS-3.3);
3. `JSON.stringify(normalized)` (HTS-3.5). Lone surrogates are already excluded, so the well-formed `JSON.stringify` of ES2019 and Rust agree on every escape.

`integerText(n)` throws `FloatNotAllowed` when `!Number.isInteger(n)` (NaN and infinities included) or `Object.is(n, -0)`, then `IntegerOutOfRange` when `Math.abs(n) >= 2 ** 53`, then returns `String(n)`. `String` gives plain decimal for every integer below 2^53 (HTS-4.1 to 4.3). Non-integers fail before the range test, as in `canonical.rs`.

**`writeJson(value): string`.** One recursive function over `Json`:
- `null`, booleans: literal text. `number`: `integerText`. `string`: `text`.
- array: elements in order, joined by `,`.
- object: map each key through NFC (after the surrogate scan), sort the normalised keys with the default `Array.prototype.sort()` (code-unit order, HTS-3.2), throw `DuplicateKeyAfterNormalization` if two neighbours are equal, and only then descend into values in sorted order. This gives the depth-first, sorted-order check of HTS-3.7. A key is written with `JSON.stringify` through `text`.
- anything else: `TypeError` (T7).

**`canonicalPreimage(input)`** runs the checks in the HTS-3.7 order, keeping each piece of text as it is produced, then assembles the output in the fixed Rust order (the UTF-16 order of the ten keys, as written in `canonical.rs`):

```
1. document_id  -> /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/ else InvalidDocumentId
2. op + data    -> DataOnDelete / MissingDataOnPut
3. v, seq, block_height, version -> integerText each
4. data         -> writeJson(data) or "null"
5. strings      -> text() of ledger, meta.actor, meta.at, meta.reason (null stays null), table, op
6. assemble     -> {"block_height":..,"data":..,"document_id":..,"ledger":..,
                    "meta":{"actor":..,"at":..,"reason":..},"op":..,"seq":..,
                    "table":..,"v":..,"version":..}
```

In step 5 every failure has the same code, so the order of those strings is not observable. Encoding is `TextEncoder`. The output order is fixed in code, not sorted at run time, because the check order differs from it; a test asserts the fixed order equals the sorted order of the ten key names.

### Merkle root (`merkle.ts`)

`merkleRoot(leaves)` first checks every entry with `isHash32` (`RangeError`, HTS-2.8). The recursion works on index ranges `[lo, hi)` of the one input array (no slice copies):
- `hi - lo = 0` gives `emptyRoot()`, `1` gives the leaf itself (HTS-5.5).
- otherwise `k` is found by doubling (`k = 1; while (k * 2 < n) k *= 2`), and the result is `nodeHash(root(lo, lo + k), root(lo + k, hi))` (HTS-5.6).

Doubling avoids bit operations and floating `log2`; `n` is an array length, far below 2^32. It is the Merkle "Split point" rule, computed as `merkle.mjs` does.

### Verifiers (`sizes.ts`, `verify.ts`)

`sizes.ts` exports `isSize(x)` (`typeof x === "number" && Number.isSafeInteger(x) && x >= 0`), `isOdd(x) = x % 2 === 1`, `half(x) = Math.floor(x / 2)` and `isPowerOfTwo(x)` (halve while even, then compare with 1). These are the only operations on sizes in `verify.ts` (T3).

Each public verifier is a thin wrapper:

```ts
export async function verifyInclusion(leaf, proof, root): Promise<boolean> {
  try { return await inclusion(leaf, proof, root); } catch { return false; }
}
```

The `try/catch` keeps HTS-6.2 true even for a null proof. Inside `inclusion` and `consistency`, the checks run in this order:

1. every size is an `isSize`; `path` is an array; every path entry and the hashes passed in are `isHash32` (HTS-6.3);
2. the size rules of HTS-6.4, 6.5 and 6.7 (the equal-size case returns before any hashing);
3. `path.length > 65` returns false (HTS-6.6), before the first digest.

The loop bodies are the bodies of `verify_inclusion` and `verify_consistency` in `verify.rs`, with `&` and `>>` replaced:

| Rust | TypeScript |
|------|-----------|
| `f & 1 == 1` | `isOdd(f)` |
| `f >>= 1` | `f = half(f)` |
| `node_hash(p, &r)` | `await nodeHash(p, r)` |
| `old.is_power_of_two()` | `isPowerOfTwo(old)` |
| `proof.path.split_first()` | `path[0]` and `path.slice(1)` after the empty-path check |

Subtractions `tree_size - 1`, `old - 1` and `new - 1` run only after the guards that make them non-negative, as in the Merkle section "Why verification never panics". Final checks (`s === 0` and root equality) compare roots with a byte-by-byte `equal` helper in `bytes.ts`. A search of `sizes.ts` and `verify.ts` for `>>`, `<<`, ` & ` and ` | ` must find nothing (HTS-6.8, run with the final checks).

## Data Models

- `types.ts` mirrors the Kernel "Public API Surface" input types (HTS-2.1, 2.2). `Json = null | boolean | number | string | Json[] | { [key: string]: Json }`. Sizes at or above 2^53 fail `isSize`.
- `errors.ts`:
  ```ts
  export type HashErrorCode = "FloatNotAllowed" | "IntegerOutOfRange" | /* the other five of HTS-2.3 */;
  export class HashError extends Error { readonly code: HashErrorCode; /* name = "HashError" */ }
  ```

### Package configuration (HTS-1)

- Root `package.json`: `private: true`, `packageManager` set to the installed pnpm version when the file is written, `scripts.test = "pnpm -r test"`, `scripts.typecheck = "pnpm -r typecheck"`. Root `pnpm-workspace.yaml`: `packages: ["skeleton/packages/*", "apps/*"]`. `pnpm-lock.yaml` is committed.
- `skeleton/packages/hash/package.json`: name `@kyrbeis/hash`, `type: module`, `exports: { ".": { "types": "./src/index.ts", "default": "./src/index.ts" } }` (T5), scripts `test` and `typecheck` of HTS-1.2, `devDependencies` `typescript` (5.3 or newer, for import attributes) and `vitest`.
- `tsconfig.json`: the HTS-1.4 options, plus `lib: ["ES2022","DOM"]`, `types: []`, `resolveJsonModule`, `skipLibCheck`, `noEmit`, `include: ["src","tests"]`.
- `vitest.config.ts`: `include: ["tests/**/*.test.ts"]`, `testTimeout: 30000`; outside the tsconfig `include`.
- `.gitignore` has only the rooted `/node_modules`; add `node_modules/` and `dist/` (HTS-1.5).

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

PBT applies to the pure functions: canonical writing, hex, root and the verifiers. Configuration (HTS-1), export shape (HTS-2.1 to 2.5), vectors (HTS-7) and named rule cases (HTS-8) use example tests or searches.

### Property 1: Hex round trip
For any byte array, `fromHex(toHex(bytes))` equals `bytes`, and `toHex` output is lowercase.

**Validates: Requirements HTS-2.6, HTS-2.7**

### Property 2: Canonical bytes ignore key order
For any generated Preimage, reordering the keys of every object leaves `canonicalPreimage` unchanged.

**Validates: Requirements HTS-3.2, HTS-9.2**

### Property 3: Leaf hash ignores Unicode form
For any generated Preimage, replacing every key and string with its NFD form leaves `canonicalPreimage` and `leafHash` unchanged.

**Validates: Requirements HTS-3.3, HTS-9.3**

### Property 4: Root agrees with an independent model
For any list of 0 to 40 hashes of 32 bytes, `merkleRoot` equals the RFC 9162 section 2.1.2 stack algorithm written in the test; one hash gives that hash, and none gives `emptyRoot()`.

**Validates: Requirements HTS-5.5, HTS-5.6**

### Property 5: Valid proofs verify and any single change fails
For any tree size 1 to 64, leaf index and old size, the proofs from `tests/support/reference.ts` verify; changing one byte of the leaf, a root or one path hash, or adding or removing one path hash, makes the verifier return false.

**Validates: Requirements HTS-6.1, HTS-6.7, HTS-6.9**

### Property 6: Verifiers are total
For any size in 0 to 2^53 - 1 or NaN, any index, and any path of 0 to 1,000 byte arrays of 0 to 40 bytes, both verifiers resolve to a boolean and never reject or throw. When a size rule of HTS-6.4 to 6.6 is broken, the result is false.

**Validates: Requirements HTS-6.2, HTS-6.3, HTS-6.4, HTS-6.5, HTS-6.6, HTS-9.4**

### Property 7: Huge identical-leaf trees verify
For sizes 2^32 + 1 and 2^40 and the indices 0, floor(n/2) and n - 1, the proof built from subtree sizes verifies, and one flipped bit fails.

**Validates: Requirements HTS-6.8, HTS-8.4**

## Error Handling

| Code | Raised in | Rule |
|------|-----------|------|
| `InvalidDocumentId`, `DataOnDelete`, `MissingDataOnPut` | `preimage.ts` | HTS-4.4 to 4.6 |
| `FloatNotAllowed`, `IntegerOutOfRange` | `numbers.ts`, called from `preimage.ts` (v, seq, block_height, version) and `json.ts` | HTS-4.1, 4.2 |
| `DuplicateKeyAfterNormalization` | `json.ts`, before descending into an object | HTS-3.4 |
| `InvalidString` | `strings.ts`, for keys and values | HTS-3.6 |

`HashError` comes only from `canonicalPreimage`; `RangeError` from `nodeHash` and `merkleRoot` (HTS-2.8); `Error` from `fromHex` (HTS-2.6); `TypeError` from T7. The verifiers throw nothing (HTS-6.2). Each step throws as it runs, so the first failure in HTS-3.7 order is the one reported.

Honest limit: the integer-valued float difference from Rust is the one stated under HTS-4.

## Testing Strategy

Property tests use `mulberry32` (`tests/support/prng.ts`) with a fixed seed in each test file, so a failure repeats; the seed and case index go in the assertion message. Each property runs 256 cases (HTS-9.1) and carries `// proves HTS-<n>` (HTS-9.5). A failing case is kept as a named example test.

| Requirement | Test file | Notes |
|-------------|-----------|-------|
| HTS-7.1 to 7.3 | `vectors.test.ts` | One `it` per `leaf_tests`, `node_test`, `empty_root`, `reject_tests` entry, named by the vector name. Compares all 64 hex characters. |
| HTS-7.4 | `vectors.test.ts` | `merkleRoot` of the first n `merkle.leaves` for n = 1 to 7; leaf = `leafHash` of the UTF-8 `input`. |
| HTS-7.5 | `vectors.test.ts` | Each proof verifies, and fails with bit 0 of a path hash (and of each other path hash) flipped. |
| HTS-2.6 to 2.8, 5.2 to 5.5 | `hex.test.ts`, `merkle-root.test.ts` | Property 1 and 4, plus bad-hex and wrong-length examples. |
| HTS-8.1, HTS-3.7 | `canonical-errors.test.ts` | One test per code; boundary values 2^53 - 1, -2^53, 18.5, -0, NaN; a value that breaks two rules shows the check order. |
| HTS-8.2 | `canonical-format.test.ts` | Exact output strings for U+1F600 vs U+E000, `\t`, `\n`, `\u001f`, `/`, a Devanagari word; the fixed top-level order equals the sorted order. |
| HTS-8.3 | `verify-malformed.test.ts` | One `it` per malformed case, each `await expect(...).resolves.toBe(false)`. |
| HTS-6.9 | `verify-valid.test.ts` | Property 5. `reference.ts` is a separate recursive RFC 6962 `mth`, `path` and `subproof` over real leaf arrays. |
| HTS-8.4 | `verify-large.test.ts` | Property 7 with `tests/support/uniform.ts`. |
| HTS-9.2, 9.3 | `properties-canonical.test.ts` | Properties 2 and 3. |
| HTS-9.4 | `properties-verify.test.ts` | Property 6. |

**Generator (`gen.ts`).** `genPreimage(rng)` picks `op` first, then builds `data` (null for delete, else a nested object or array of depth at most 4 with strings and safe integers, no floats). Strings are drawn from a pool covering ASCII, quote and backslash, control characters, precomposed and combining accents, Devanagari, U+1F600 and U+E000. Keys inside one object are de-duplicated by their NFC form, so a generated value is always valid. `genPreimage` is checked by the test file: at least 50 distinct values by `JSON.stringify` (HTS-9.1), and at least one case where `toNfd` changes a string. Without the second check Property 3 could not fail.

**Transformations.** `shuffleKeys(value, rng)` rebuilds every object with its keys inserted in a Fisher-Yates order. `toNfd(value)` rebuilds keys and strings with `normalize("NFD")`. Both apply to the whole `PreimageInput`, including `meta`.

**Verifier fuzz.** Sizes come half the time from an edge list (0, 1, 2, 2^32 - 1, 2^32 + 1, 2^53 - 1, NaN, -1, 1.5) and otherwise from `floor(rng() * 2 ** 53)`. Path lengths are biased towards 60 to 70 so the cap of 65 is hit. Entries have 32 bytes half the time, so cases reach both the hashing loop and the length guard.

**Identical-leaf trees (`uniform.ts`).** If all `n` leaves equal one hash `L`, the root of any subtree depends only on its size `s`. `rootOf(s)` is memoised by `s`: `L` for 1, otherwise `nodeHash(rootOf(k), rootOf(s - k))` with `k` from the doubling split. About 2 log2 n distinct sizes occur. `inclusionPath(m, n)` follows PATH from Merkle "Inclusion proof: RFC 6962 PATH" and `consistencyPath(old, n)` follows SUBPROOF from "Consistency proof: RFC 6962 SUBPROOF", each with `mth(slice)` replaced by `rootOf(size)`. They recurse on sizes only, so 2^40 leaves cost about 80 digests. For `n` up to 64 the test first compares `uniform.ts` with `reference.ts`, so a bug in the helper cannot hide.

**Final checks** (HTS-10) are the listed commands and searches, plus the bit-operator search above.
