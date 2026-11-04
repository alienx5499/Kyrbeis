# Design Document: Merkle Proofs

## Overview

This feature adds the Merkle tree to Kyrbeis as the pure domain module `domain::merkle` in a new crate, `kyrbeis-ledger`. The module builds the RFC 6962 tree over leaf hashes in journal order, computes the root for any prefix of the journal, generates inclusion proofs and consistency proofs, checks both kinds of proof without the tree, and keeps a frontier so a later commit can extend the tree without reading every leaf. It also adds a `merkle` section to `skeleton/vectors/vectors.json`, written by independent Node code.

A root and a tree size are the `root` and `tree_size` of a digest. The journal, `tip_seq`, the database, anchoring and verification of stored data are out of scope. This design covers the requirements MRK-1 to MRK-7 in `requirements.md`.

### What this module does and does not do

The module helps detect tampering. A proof that checks out against a digest shows that a revision is in the journal that produced the digest. It does not stop anyone from rewriting history. Once a digest is confirmed by an anchor, a rewrite of the covered history cannot go without being detected. Until then, the protection window is open and the digest alone is only as trustworthy as the place it is stored.

### Design principles

1. **Fixed rules, no invention.** All hashing goes through `leaf_hash`, `node_hash` and `empty_root` of `kyrbeis-hash`. The tree shape is RFC 6962. The checks are RFC 9162.
2. **Pure and total.** No IO, no async, no clock, no randomness. Verification returns a `bool` for every input and never panics.
3. **Slices, not copies.** Roots and proofs read the stored leaf vector through slices. No second copy of the leaves is made.
4. **Small files, one job each.** Five source files in the module, none over 300 lines.
5. **Independent vectors.** The expected values come from Node code that shares nothing with Rust.

### Decisions already taken

| ID | Decision | Where it shows up in this design |
|----|----------|----------------------------------|
| D1 | `IndexOutOfRange` and `InvalidRange` win over `SizeOutOfRange`. Checks on the arguments alone run first, then the size-versus-leaf-count check. | Algorithms, `inclusion_proof` and `consistency_proof`; Error Handling; Property 8 |
| D2 | Vectors store each test leaf as its input string plus its leaf hash. | Data Models, vector shape |
| D3 | The `merkle` key is the first key of the top-level object in `vectors.json`, so `git diff` shows only added lines. | Vector generator |
| D4 | Requirement headings stay as they are. | Traceability table |

### Points this design settles that the requirements leave open

These are choices made here. Each is small, and each can be reversed before the code is written.

| ID | Choice | Reason |
|----|--------|--------|
| X1 | `Hash`, `InclusionProof` and `ConsistencyProof` live in `verify.rs`. | MRK-6.6 fixes the file list, and `mod.rs` may hold no types (MRK-6.7). `verify.rs` depends on nothing inside the module, so every other file can import from it without a cycle. |
| X2 | `Frontier::push` returns `Result<(), MerkleError>` and fails with `SizeOutOfRange` only when the size is already `u64::MAX`. | A plain `size + 1` would overflow and panic in a debug build. `from_parts` accepts any size, so `u64::MAX` is reachable. |
| X3 | The Merkle vector code lives in a new file, `skeleton/vectors/merkle.mjs`, imported by `generate.mjs`. | `generate.mjs` is 263 lines today. Adding about 110 lines of Merkle code would break the 300-line limit. |
| X4 | `generate.mjs` writes `vectors.json` through a temporary file and a rename. | MRK-7.17 requires the old content to survive a failed write. Today the script calls `writeFileSync` directly, which truncates the file first. |
| X5 | `tests/merkle_vectors.rs` reads the `merkle` section with `serde_json`, a development dependency. | The hand-written reader needed about 150 lines and pushed the file to 430 lines, over the 300-line limit (MRK-6.9); the user chose to allow `serde_json` for development only (MRK-6.5 updated). |
| X6 | Test helpers are repeated in each test file. | MRK-6.6 lists exactly six test files, so a shared `tests/common/mod.rs` is not allowed. The fourth file, `tests/merkle_proof_rules.rs`, was added by the user's decision because `merkle_rules.rs` would pass 300 lines (MRK-6.9). The fifth file, `tests/merkle_more_properties.rs`, was added by the user's decision because `merkle_properties.rs` would pass 300 lines (MRK-6.9) once Properties 4, 6 and 7 were added. The sixth file, `tests/merkle_sweeps.rs`, was added by the user's decision to hold the deterministic sweeps and keep every file under 300 lines (MRK-6.9). |

## Architecture

### Crate layout

```
skeleton/crates/kyrbeis-ledger/
├── Cargo.toml
├── src/
│   ├── lib.rs                      # module declaration and crate-root re-exports
│   └── domain/
│       ├── mod.rs                  # `pub mod merkle;`
│       └── merkle/
│           ├── mod.rs              # module declarations and `pub use` only
│           ├── error.rs            # MerkleError
│           ├── verify.rs           # Hash, InclusionProof, ConsistencyProof, verify_*
│           ├── frontier.rs         # Frontier
│           └── tree.rs             # MerkleTree, split, root, PATH, SUBPROOF
└── tests/
    ├── merkle_vectors.rs
    ├── merkle_rules.rs
    ├── merkle_proof_rules.rs
    ├── merkle_properties.rs
    ├── merkle_more_properties.rs
    ├── merkle_sweeps.rs
    └── regressions/
        ├── merkle_properties.txt   # proptest seeds, created on first failure
        └── merkle_more_properties.txt  # same, for merkle_more_properties.rs
```

### Dependency direction

Arrows point from a file to what it imports. Nothing points back, and nothing outside `kyrbeis-hash` is imported.

```mermaid
flowchart LR
    lib[lib.rs] --> domain[domain/mod.rs] --> mmod[merkle/mod.rs]
    mmod --> tree
    mmod --> frontier
    mmod --> verify
    mmod --> error
    tree --> frontier
    tree --> verify
    tree --> error
    frontier --> verify
    frontier --> error
    tree --> hashk[kyrbeis-hash]
    frontier --> hashk
    verify --> hashk
```

`domain` is core code: no IO, no async, no `static` state. Later application services and ports in the same crate will depend on `domain`, never the other way round (structure steering).

### What each file owns

| File | Owns | Public items it exports | Expected lines |
|------|------|-------------------------|----------------|
| `src/lib.rs` | `pub mod domain;` and the crate-root `pub use` list | re-exports `Hash`, `MerkleTree`, `Frontier`, `InclusionProof`, `ConsistencyProof`, `MerkleError`, `verify_inclusion`, `verify_consistency` | 10 to 15 |
| `src/domain/mod.rs` | `pub mod merkle;` | none | 2 to 4 |
| `src/domain/merkle/mod.rs` | `mod` declarations and `pub use` | the same eight items | 10 to 15 |
| `error.rs` | the `MerkleError` enum, `Display`, `Error` | `MerkleError` | 40 to 55 |
| `verify.rs` | `Hash`, the two proof structs, `MAX_PATH_LEN`, the two verifiers | `Hash`, `InclusionProof`, `ConsistencyProof`, `verify_inclusion`, `verify_consistency` | 120 to 160 |
| `frontier.rs` | `Frontier`, the binary-counter merge, the root fold, `from_parts` validation | `Frontier` | 110 to 150 |
| `tree.rs` | `MerkleTree`, `split_point`, `split`, `subtree_root`, `build_path`, `build_subproof`, the error-precedence checks | `MerkleTree` | 190 to 240 |

These are estimates from the pseudocode below with doc comments, not measured counts.

### Where the 300-line limit bites

`tree.rs` is the file most likely to reach the limit, because it holds the tree, the split, the root and both proof generators. If it passes about 280 lines, the right response is a requirements change that adds one file (for example `src/domain/merkle/path.rs` for `build_path` and `build_subproof`). Squeezing the code is the wrong response. MRK-6.6 lists the files exactly, so adding a file is not something the implementation may do alone.

The limit also applies to the tests. `merkle_properties.rs` and `merkle_more_properties.rs` together hold nine `proptest!` properties plus their generators and are the files most at risk. Generators must stay compact, and sweeps over sizes should be written as loops.

### Commands and queries

`MerkleTree::push` and `Frontier::push` are the only commands. They return nothing, or an error. Every other method takes `&self` and never writes. The verifiers are free functions over borrowed data.

## Components and Interfaces

### Public API

The crate root exports exactly eight items. Signatures are final.

```rust
// verify.rs
pub type Hash = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InclusionProof {
    pub leaf_index: u64,
    pub tree_size: u64,
    pub path: Vec<Hash>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsistencyProof {
    pub old_size: u64,
    pub new_size: u64,
    pub path: Vec<Hash>,
}

pub fn verify_inclusion(leaf_hash: &Hash, proof: &InclusionProof, root: &Hash) -> bool;
pub fn verify_consistency(old_root: &Hash, new_root: &Hash, proof: &ConsistencyProof) -> bool;

// error.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MerkleError {
    IndexOutOfRange,
    SizeOutOfRange,
    InvalidRange,
    InvalidFrontier,
}
// impl std::fmt::Display for MerkleError { ... }   written by hand
// impl std::error::Error for MerkleError {}

// tree.rs
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MerkleTree { /* leaves: Vec<Hash>, private */ }

impl MerkleTree {
    pub fn new() -> Self;
    pub fn from_leaves(leaves: Vec<Hash>) -> Self;
    pub fn push(&mut self, leaf: Hash);
    pub fn size(&self) -> u64;
    pub fn root_at(&self, size: u64) -> Result<Hash, MerkleError>;
    pub fn inclusion_proof(&self, leaf_index: u64, tree_size: u64)
        -> Result<InclusionProof, MerkleError>;
    pub fn consistency_proof(&self, old_size: u64, new_size: u64)
        -> Result<ConsistencyProof, MerkleError>;
    pub fn frontier(&self) -> Frontier;
}

// frontier.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frontier { /* size: u64, edge: Vec<Hash>, private */ }

impl Frontier {
    pub fn empty() -> Self;
    pub fn push(&mut self, leaf_hash: Hash) -> Result<(), MerkleError>;
    pub fn size(&self) -> u64;
    pub fn edge(&self) -> &[Hash];
    pub fn root(&self) -> Hash;
    pub fn from_parts(size: u64, hashes: Vec<Hash>) -> Result<Self, MerkleError>;
    pub(super) fn from_leaves(leaves: &[Hash]) -> Self;   // used by MerkleTree::frontier
}
```

### Signature decisions

| Question | Choice | Reason |
|----------|--------|--------|
| Do `root_at`, `inclusion_proof` and `consistency_proof` return `Result`? | Yes. Each returns `Result<_, MerkleError>`. | MRK-3 names an error for every bad argument. |
| Do the verifiers take references? | Yes: `&Hash`, `&InclusionProof`, `&ConsistencyProof`. | An auditor can keep the proof and reuse it. Nothing is moved or copied. |
| Do the verifiers return `Result`? | No. They return `bool`. | MRK-4.1: a damaged proof is "not verified", never an error. |
| Do the proofs derive `Debug, Clone, PartialEq, Eq`? | Yes. Fields are `pub`. | Tests build forged proofs by struct literal, and compare proofs for equality. A proof is small, so `Clone` is cheap. |
| Does `MerkleTree` derive `Clone`? | No. It derives `Debug, Default, PartialEq, Eq`. | Nothing needs to copy all leaves. `PartialEq` lets a test show that a failed call left the tree unchanged (MRK-1.5). |
| Does `Frontier` derive `Clone`? | Yes, plus `Debug, PartialEq, Eq`. | It holds at most 64 hashes. A commit may keep a copy before it tries a block. |
| `MerkleError` derives | `Debug, Clone, Copy, PartialEq, Eq` only. | `Display` and `Error` are written by hand (MRK-3.8). The derives are the standard-library ones needed by `Error` and by tests. No `thiserror`. |
| `size()` return type | `u64`. | MRK-1.7. Computed as `u64::try_from(len).unwrap_or(u64::MAX)`, which cannot panic and cannot be reached on any current target. |
| Is there a `root()` on `MerkleTree`? | No. | `root_at(size())` does the job. A second way to ask the same thing is not needed. |
| `Frontier::push` return type | `Result<(), MerkleError>` (decision X2). | Avoids an overflow panic at size `u64::MAX`. |
| `Frontier` offers proofs? | No. | MRK-5.10. See "Why the frontier is enough for commits and not for proofs". |

### From `u64` sizes to slice indexes

The public API speaks `u64`, because a digest stores `tree_size` as a number that does not depend on the machine. Inside `tree.rs`, one function converts it, once, at the edge:

```rust
/// The first `size` leaves, or `SizeOutOfRange`. The only place a u64 size becomes an index.
fn prefix(&self, size: u64) -> Result<&[Hash], MerkleError> {
    let n = usize::try_from(size).map_err(|_| MerkleError::SizeOutOfRange)?;
    self.leaves.get(..n).ok_or(MerkleError::SizeOutOfRange)
}
```

- There is no `as` cast anywhere in `src`. Every conversion is `try_from`, `from`, or `count_ones` widened with `u64::from`.
- `Vec::get(..n)` returns `None` when `n` is above the length, so no indexing happens before the size is known to fit.
- On a 32-bit target, a `size` above `usize::MAX` makes `try_from` fail. The result is `SizeOutOfRange`, which is the correct answer, because no tree on that target can hold that many leaves.
- After `prefix` succeeds, the working value is a slice. Its length is a `usize` that is at most the number of leaves. Everything after that point (`split`, `build_path`, `build_subproof`) works on slice lengths and positions as `usize`, with no further conversion.
- `leaf_index` and `old_size` are converted after the range checks. At that point they are below a size that already fits, so `try_from` cannot fail. The `map_err` on those two calls exists so the code has no `unwrap`, and the branch is unreachable.
- The verifiers never convert a size to `usize`. They work in `u64` with shifts and comparisons only, so they behave the same on every target.

### Split point

The split point of `n` leaves is the largest power of two strictly less than `n`. It is the highest set bit of `n - 1`, for `n >= 2`. This uses no floats and no loop:

```rust
/// Largest power of two strictly less than n. None when n < 2.
fn split_point(n: usize) -> Option<usize> {
    let bit = n.checked_sub(1)?.checked_ilog2()?; // None for n = 0 and n = 1
    1usize.checked_shl(bit)                        // bit < usize::BITS, so this is Some
}
```

Checks: n = 2 gives `n - 1 = 1`, bit 0, k = 1. n = 7 gives 6, bit 2, k = 4. n = 8 gives 7, bit 2, k = 4 (strictly less than 8). n = 5 gives 4, bit 2, k = 4.

The same rule written for `u64` is safe for every `n` up to `u64::MAX`: `u64::MAX - 1` has its highest bit at position 63, so k is `2^63`, which fits. Two tempting shortcuts are not safe. `n.next_power_of_two() / 2` panics in a debug build (and returns 0 in a release build) when `n` is above `2^63`, and it returns 0 for `n = 1`. A float `log2` loses precision above `2^53`. Only the highest-bit form is correct over the whole range. The module needs the `usize` form only, because every split works on a slice that exists in memory.

A helper cuts a slice at the split point without indexing:

```rust
/// (left, right) at the Split_Point. None when there are fewer than 2 leaves.
fn split(leaves: &[Hash]) -> Option<(&[Hash], &[Hash])> {
    let k = split_point(leaves.len())?;
    leaves.split_at_checked(k)
}
```

`split_at_checked` returns `None` instead of panicking. Both functions are stable on the current Rust toolchain (edition 2024).

### Root over a slice (MRK-1)

```rust
fn subtree_root(leaves: &[Hash]) -> Hash {
    match split(leaves) {
        Some((left, right)) => node_hash(&subtree_root(left), &subtree_root(right)),
        // fewer than two leaves: empty_root() for none, the leaf itself for one
        None => leaves.first().copied().unwrap_or_else(empty_root),
    }
}
```

The single leaf is returned as it is, with no further hashing (MRK-1.2). The recursion depth is at most the bit length of the leaf count, so at most 64. The work is `n - 1` calls to `node_hash`. No leaf is copied; `copied()` copies one 32-byte hash value, not a leaf vector.

`root_at(size)` is `Ok(subtree_root(self.prefix(size)?))`. `root_at(0)` therefore returns `empty_root()`.

### Inclusion proof: RFC 6962 PATH (MRK-2.1, MRK-3.1, MRK-3.2)

[RFC 9162 section 2.1.3.1](https://www.rfc-editor.org/rfc/rfc9162#section-2.1.3.1) restates the PATH rule of RFC 6962 section 2.1.1: for `n > 1` and split point `k`, `PATH(m, D[n]) = PATH(m, D[0:k]) : MTH(D[k:n])` when `m < k`, and `PATH(m - k, D[k:n]) : MTH(D[0:k])` otherwise. The path for a single leaf is empty. The sibling is added after the recursive call, so the path runs from the leaf upward.

```rust
fn build_path(m: usize, leaves: &[Hash], out: &mut Vec<Hash>) {
    let Some((left, right)) = split(leaves) else { return };   // one leaf: empty path
    if m < left.len() {
        build_path(m, left, out);
        out.push(subtree_root(right));
    } else {
        build_path(m - left.len(), right, out); // m >= left.len(), so no underflow
        out.push(subtree_root(left));
    }
}
```

```rust
pub fn inclusion_proof(&self, leaf_index: u64, tree_size: u64)
    -> Result<InclusionProof, MerkleError>
{
    if leaf_index >= tree_size { return Err(MerkleError::IndexOutOfRange); } // argument check first (D1)
    let leaves = self.prefix(tree_size)?;                                    // then the size check
    let m = usize::try_from(leaf_index).map_err(|_| MerkleError::IndexOutOfRange)?; // unreachable
    let mut path = Vec::new();
    build_path(m, leaves, &mut path);
    Ok(InclusionProof { leaf_index, tree_size, path })
}
```

`inclusion_proof(5, 3)` on a tree of 2 leaves stops at the first line with `IndexOutOfRange`, as MRK-3.7 requires. The result does not depend on the number of leaves. The path has one hash per level between the leaf and the root, so at most `ceil(log2(tree_size))` hashes (MRK-2.10). Each sibling subtree is hashed once, so a proof costs at most `n - 1` calls to `node_hash`.

### Consistency proof: RFC 6962 SUBPROOF (MRK-2.2, MRK-2.11, MRK-3.3 to MRK-3.5)

[RFC 9162 section 2.1.4.1](https://www.rfc-editor.org/rfc/rfc9162#section-2.1.4.1) defines `PROOF(m, D[n]) = SUBPROOF(m, D[n], true)`. The boolean `b` says whether the subtree `D[0:m]` is a complete subtree of the tree for which the proof was first asked, which means its hash is already known to the verifier. The rules are:

- `SUBPROOF(m, D[m], true)` is empty.
- `SUBPROOF(m, D[m], false)` is `{MTH(D[m])}`.
- For `m < n`, with split point `k`: if `m <= k`, `SUBPROOF(m, D[0:k], b) : MTH(D[k:n])`. If `m > k`, `SUBPROOF(m - k, D[k:n], false) : MTH(D[0:k])`.

```rust
fn build_subproof(m: usize, leaves: &[Hash], b: bool, out: &mut Vec<Hash>) {
    if m == leaves.len() {
        if !b { out.push(subtree_root(leaves)); }   // b is true only at the very top
        return;
    }
    let Some((left, right)) = split(leaves) else { return };
    if m <= left.len() {
        build_subproof(m, left, b, out);
        out.push(subtree_root(right));
    } else {
        build_subproof(m - left.len(), right, false, out);
        out.push(subtree_root(left));
    }
}
```

```rust
pub fn consistency_proof(&self, old_size: u64, new_size: u64)
    -> Result<ConsistencyProof, MerkleError>
{
    if old_size == 0 || old_size > new_size { return Err(MerkleError::InvalidRange); } // argument checks first (D1)
    let leaves = self.prefix(new_size)?;                                               // then the size check
    let m = usize::try_from(old_size).map_err(|_| MerkleError::InvalidRange)?;         // unreachable
    let mut path = Vec::new();
    build_subproof(m, leaves, true, &mut path);  // m == leaves.len() with b = true gives an empty path
    Ok(ConsistencyProof { old_size, new_size, path })
}
```

When `old_size == new_size`, the first test in `build_subproof` hits `m == leaves.len()` with `b = true`, so the path is empty with no special case (MRK-2.11). RFC 9162 defines `PROOF` only for `0 < m < n`; the equal case is the natural extension, and the verifier handles it on its own (see below). The case `m > leaves.len()` cannot occur, because `old_size <= new_size` is checked before any slicing.

`consistency_proof(0, 9)` on a tree of 2 leaves stops at the first line with `InvalidRange`, as MRK-3.7 requires.

### Verification: RFC 9162 iterative algorithms

The verifiers use only their three arguments and `node_hash`. They never see a leaf list and never rebuild the tree (MRK-2.5). In the code below `f` is the RFC's `fn` and `s` is its `sn`, because `fn` is a Rust keyword. `LSB(x)` is `x & 1 == 1`.

```rust
/// ceil(log2(u64::MAX)) + 1, the longest path RFC 9162 section 2.1.4.1 can give for a u64 size.
const MAX_PATH_LEN: usize = 65;
```

#### Inclusion ([RFC 9162 section 2.1.3.2](https://www.rfc-editor.org/rfc/rfc9162#section-2.1.3.2))

```rust
pub fn verify_inclusion(leaf_hash: &Hash, proof: &InclusionProof, root: &Hash) -> bool {
    // Step 1. This also rejects tree_size == 0, because no leaf_index is below 0.
    if proof.leaf_index >= proof.tree_size || proof.path.len() > MAX_PATH_LEN {
        return false;
    }
    let mut f = proof.leaf_index;
    let mut s = proof.tree_size - 1;        // step 2. tree_size >= 1 here, so no underflow
    let mut r = *leaf_hash;                 // step 3
    for p in &proof.path {                  // step 4
        if s == 0 { return false; }         // 4a. more hashes than the sizes allow
        if f & 1 == 1 || f == s {           // 4b
            r = node_hash(p, &r);
            if f & 1 == 0 {                 // 4b ii. shift both until LSB(f) is set or f is 0
                while f & 1 == 0 && f != 0 { f >>= 1; s >>= 1; }
            }
        } else {
            r = node_hash(&r, p);
        }
        f >>= 1; s >>= 1;                   // 4c
    }
    s == 0 && r == *root                    // step 5
}
```

#### Consistency ([RFC 9162 section 2.1.4.2](https://www.rfc-editor.org/rfc/rfc9162#section-2.1.4.2))

The RFC requires `0 < first < second`. MRK-4 adds the rejection of `old_size == 0` and `old_size > new_size`, and gives the equal case its own rule (MRK-4.9, MRK-4.10).

```rust
pub fn verify_consistency(old_root: &Hash, new_root: &Hash, proof: &ConsistencyProof) -> bool {
    let (old, new) = (proof.old_size, proof.new_size);
    if old == 0 || old > new || proof.path.len() > MAX_PATH_LEN { return false; }
    if old == new {
        return proof.path.is_empty() && old_root == new_root;       // MRK-4.9, MRK-4.10
    }
    // From here 0 < old < new.
    if proof.path.is_empty() { return false; }                      // step 1
    // Step 2 prepends old_root when old is a power of two. Instead of building a new
    // array, pick the starting hash and the rest of the path.
    let (start, rest): (Hash, &[Hash]) = if old.is_power_of_two() {
        (*old_root, proof.path.as_slice())
    } else {
        match proof.path.split_first() {
            Some((first, tail)) => (*first, tail),
            None => return false,                                   // unreachable, path is not empty
        }
    };
    let mut f = old - 1;                    // step 3. old >= 1, so no underflow
    let mut s = new - 1;
    while f & 1 == 1 { f >>= 1; s >>= 1; }  // step 4
    let (mut fr, mut sr) = (start, start);  // step 5
    for c in rest {                         // step 6
        if s == 0 { return false; }        // 6a
        if f & 1 == 1 || f == s {          // 6b
            fr = node_hash(c, &fr);
            sr = node_hash(c, &sr);
            if f & 1 == 0 {
                while f & 1 == 0 && f != 0 { f >>= 1; s >>= 1; }
            }
        } else {
            sr = node_hash(&sr, c);
        }
        f >>= 1; s >>= 1;                  // 6c
    }
    fr == *old_root && sr == *new_root && s == 0   // step 7
}
```

When `old` is a power of two, the RFC's prepended `first_hash` is `old_root`. The code starts `fr` and `sr` from `old_root` and walks the whole path, which gives the same result without copying the path.

### Why verification never panics

MRK-4.1 asks for a `bool` for every input: any size up to `u64::MAX`, any path length up to 1,000, any hash values. Each possible panic source is closed off by construction:

| Risk | How it is closed |
|------|------------------|
| Indexing out of bounds | `verify.rs` never indexes. It iterates (`for p in &path`) and uses `split_first`. |
| Subtraction underflow | The only subtractions are `tree_size - 1` and `old - 1` and `new - 1`. They run after `leaf_index >= tree_size` is rejected (so `tree_size >= 1`) and after `old == 0 || old > new` is rejected (so `old >= 1` and `new > old`). | In `tree.rs`, `build_path` and `build_subproof` use `m.saturating_sub(left.len())` on the right-hand branch, where `m >= left.len()` already holds; saturating keeps the code free of an unchecked subtraction without changing the result. |
| Addition or multiplication overflow | None. The verifiers do no arithmetic on sizes except those subtractions, shifts and comparisons. |
| Shift by 64 or more | Every shift is `>>= 1`, a constant below 64. |
| Unbounded work | `path.len() > MAX_PATH_LEN` returns `false` before any hashing. The cap is derived from the largest legal path, `ceil(log2(u64::MAX)) + 1 = 65`. It only rejects proofs that no `u64` size could produce. Independently of the cap, `s` is shifted right at least once per iteration, so after at most 64 iterations `s == 0` and the next hash triggers step 4a or 6a. The two inner `while` loops shift `f` right once per pass and stop when `f` is 0 or odd, so they run at most 64 passes. |
| Huge allocation | None. The verifiers allocate nothing. A 1,000-hash path is read in place, and rejected after the length check. |
| Recursion | None. Both verifiers are iterative. |
| Wrong path length | Too long: step 4a or 6a returns `false` once `s == 0`. Too short: the final `s == 0` test fails (or, for a short consistency path, a root mismatch). This is exactly the "number of hashes the RFC algorithm consumes" required by MRK-4.4. |
| `unwrap` and `expect` | None in `src`. |

### Worked example: seven leaves

Let `L0` to `L6` be the seven leaf hashes. For `n = 7` the split point is 4. The right part, leaves 4 to 6, has `n = 3`, so it splits at 2. Its left part, leaves 4 and 5, splits at 1. Leaf 6 stands alone.

```
split(7)   -> k = 4:  left = leaves 0..4, right = leaves 4..7
split(4)   -> k = 2:  leaves 0..2 | leaves 2..4
split(2)   -> k = 1:  L0 | L1,   and later L2 | L3
split(3)   -> k = 2:  leaves 4..6 | L6
split(2)   -> k = 1:  L4 | L5
```

Naming each node by the leaves it covers, with `N(x, y) = node_hash(x, y)`:

```mermaid
flowchart TD
    R["root7 = N(A, B)"] --> A["A = N(N01, N23)"]
    R --> B["B = N(N45, L6)"]
    A --> N01["N01 = N(L0, L1)"]
    A --> N23["N23 = N(L2, L3)"]
    B --> N45["N45 = N(L4, L5)"]
    B --> L6[L6]
    N01 --> L0 & L1
    N23 --> L2 & L3
    N45 --> L4 & L5
```

**Inclusion path for index 3 at size 7.** `PATH(3, D7)`: 3 < 4, so recurse into `D[0:4]` and then add `B`. In `D[0:4]` (k = 2), 3 is not below 2, so recurse into `D[2:4]` with index 1 and then add `N01`. In `D[2:4]` (k = 1), 1 is not below 1, so recurse into the single leaf `L3` with index 0 (empty path) and then add `L2`. Result, leaf side first: `[L2, N01, B]`. Three hashes. The verifier replays it: `f = 3, s = 6`. `L2`: `f` is odd, so `r = N(L2, L3) = N23`; shift to `f = 1, s = 3`. `N01`: `f` is odd, so `r = N(N01, N23) = A`; shift to `f = 0, s = 1`. `B`: `f` is even and not equal to `s`, so `r = N(A, B)`; shift to `f = 0, s = 0`. Then `s == 0` and `r` is `root7`.

**Inclusion path for index 6 at size 7.** 6 is at least 4, so recurse into `D[4:7]` with index 2 and add `A`. In `D[4:7]` (k = 2), 2 is not below 2, so recurse into `L6` and add `N45`. Result: `[N45, A]`. Two hashes.

**Consistency path from 4 to 7.** `SUBPROOF(4, D7, true)`: 4 <= 4, so recurse into `D[0:4]` with 4 and `b = true`, which is empty because 4 equals the length and `b` is true, then add `B`. Result: `[B]`. One hash. The verifier sees that 4 is a power of two, so it starts from `old_root`, which is `A`, and combines it with `B` to get `root7`.

**Consistency path from 3 to 7.** `SUBPROOF(3, D7, true)`: 3 <= 4, so recurse into `D[0:4]` and add `B`. In `D[0:4]` (k = 2), 3 > 2, so recurse into `D[2:4]` with `m = 1` and `b = false`, then add `N01`. In `D[2:4]` (k = 1), 1 <= 1, so recurse into `D[2:3]` and add `L3`. In `D[2:3]`, 1 equals the length and `b` is false, so the result is `{L2}`. Result: `[L2, L3, N01, B]`. Four hashes. The verifier replays it: `old = 3` is not a power of two, so it starts from the first path hash, `L2`, as both `fr` and `sr`, with `f = 2, s = 6`. `L3`: `f` is even and differs from `s`, so only `sr = N(L2, L3) = N23`; shift to `f = 1, s = 3`. `N01`: `f` is odd, so `fr = N(N01, L2)`, which is the root of three leaves, and `sr = N(N01, N23) = A`; shift to `f = 0, s = 1`. `B`: `f` is even and differs from `s`, so `sr = N(A, B) = root7`; shift to `f = 0, s = 0`. Then `fr` equals the old root, `sr` equals the new root and `s == 0`.

These shapes match MRK-7. The position-by-position match with the expected prefixes in MRK-7 is below.

| Vector (MRK-7) | Hashes in order | Expected prefixes from the requirements |
|----------------|-----------------|-----------------------------------------|
| inclusion 3 at 7 | `L2, N01, B` | `fca89f57`, `60a53eed`, `8eae6bd3` |
| inclusion 6 at 7 | `N45, A` | `985bb5d3`, `bdd1c5ff` |
| consistency 4 to 7 | `B` | `8eae6bd3` |
| consistency 3 to 7 | `L2, L3, N01, B` | `fca89f57`, `f7683632`, `60a53eed`, `8eae6bd3` |

The prefixes agree with the algorithm: `N01` is the root at size 2 (`60a53eed`), `A` is the root at size 4 (`bdd1c5ff`), and `B` is the only hash in the 4-to-7 proof (`8eae6bd3`). This design did not recompute them. The test suite and the generator are what fix them (MRK-7.13, MRK-7.14).

### Why the frontier is enough for commits and not for proofs

**The edge.** The tree over `n` leaves is a left-to-right list of perfect subtrees, one per set bit of `n`, largest first. For `n = 7` (binary 111) these are `A` (leaves 0 to 3), `N45` (leaves 4 and 5) and `L6`. The Frontier stores `n` and the root hash of each of these subtrees. That list is the edge. Its length is `n.count_ones()`, at most 64.

**Enough for the root.** The root of the whole tree is the edge folded from the right: the smallest subtree is the right child, and each larger subtree is the left child of the result so far. For `n = 7`: `N(A, N(N45, L6))`, which is `root7`. This follows from RFC 6962: when `n` is not a power of two, the split point is the highest set bit of `n`, so the left child is the largest perfect subtree and the right child is the tree of the remaining leaves, and the argument repeats. When `n` is a power of two, the edge is the one perfect root. The fold is:

```rust
pub fn root(&self) -> Hash {
    let mut smallest_first = self.edge.iter().rev();
    let Some(last) = smallest_first.next() else { return empty_root() };
    smallest_first.fold(*last, |acc, left| node_hash(left, &acc))
}
```

A single-leaf edge is returned unchanged (MRK-5.12), and an empty edge gives `empty_root()` (MRK-5.2).

**Enough to append.** Adding a leaf is a binary-counter increment. The number of trailing 1 bits in the size is the number of merges. Each merge combines the smallest subtree on the edge (the left child) with the subtree built so far (the right child), exactly as the stack algorithm in [RFC 9162 section 2.1.2](https://www.rfc-editor.org/rfc/rfc9162#section-2.1.2) does.

```rust
/// Merge `leaf` into `edge`, given the size before the push. Never indexes.
fn merge_in(edge: &mut Vec<Hash>, size_before: u64, leaf: Hash) {
    let mut carry = leaf;
    let mut bits = size_before;
    while bits & 1 == 1 {                       // one merge per trailing 1 bit
        let Some(left) = edge.pop() else { break };   // cannot fail: len == popcount(size)
        carry = node_hash(&left, &carry);
        bits >>= 1;
    }
    edge.push(carry);
}

pub fn push(&mut self, leaf_hash: Hash) -> Result<(), MerkleError> {
    let next = self.size.checked_add(1).ok_or(MerkleError::SizeOutOfRange)?;
    merge_in(&mut self.edge, self.size, leaf_hash);
    self.size = next;
    Ok(())
}
```

Pushing a leaf onto the 7-leaf edge `[A, N45, L6]` has three trailing 1 bits. `L6` merges with the new leaf to give `N67`, then `N45` merges with that, then `A` merges with that. The edge becomes the single hash for 8 leaves. A commit therefore reads at most 64 stored hashes and does at most 64 `node_hash` calls. The check `checked_add` runs before the merge, so a failed push leaves the Frontier unchanged.

**Not enough for proofs.** An inclusion proof for leaf 3 needs `L2` and `N01`. Both sit inside `A`, and the edge keeps only `A`. A consistency proof from 3 to 7 needs `L2`, `L3` and `N01` for the same reason. The edge holds the top hash of each perfect subtree and none of the hashes inside it. A proof needs the sibling at every level, so it needs the leaves (this design) or every interior node (a different storage design). That is why the Frontier offers no `inclusion_proof` or `consistency_proof` (MRK-5.10), and why `MerkleTree`, which holds the leaves, does.

**`from_parts`.** The edge has one hash per set bit of the size, so `from_parts` checks exactly that count and nothing else:

```rust
pub fn from_parts(size: u64, hashes: Vec<Hash>) -> Result<Self, MerkleError> {
    let expected = u64::from(size.count_ones());
    if u64::try_from(hashes.len()).ok() != Some(expected) {
        return Err(MerkleError::InvalidFrontier);
    }
    Ok(Frontier { size, edge: hashes })
}
```

Size zero with an empty list is accepted, since `count_ones` of 0 is 0. `from_parts` cannot tell whether the hashes are the right ones. A caller who passes wrong hashes gets a Frontier whose root is wrong, and that wrong root is caught only when verification compares it with a stored digest, which is a later feature.

`MerkleTree::frontier()` calls `Frontier::from_leaves(&self.leaves)`, a `pub(super)` function in `frontier.rs` that runs `merge_in` over the slice with a running `u64` counter (`saturating_add`) and so cannot fail. This keeps the dependency one-way (`tree` imports `frontier`) and leaves `tree.rs` free of any trusted-construction back door.

### Vector generator

#### Current state (read from the repository, not changed by this design)

`skeleton/vectors/generate.mjs` is 263 lines, an ES module run from the repository root as `node skeleton/vectors/generate.mjs`. It imports only `crypto` and `fs`. It builds one object, `vectors`, with the keys in this order: `leaf_tests`, `node_test`, `empty_root`, `reject_tests`. It then writes it with `fs.writeFileSync('skeleton/vectors/vectors.json', JSON.stringify(vectors, null, 2))`. There is no trailing newline: the file ends with `}` and no `\n`. There is no error handling around the write. `vectors.json` is 148 lines today.

#### Changes

1. **New file `skeleton/vectors/merkle.mjs`** (decision X3). It imports only `crypto`, exports one function, `merkleVectors()`, and holds the independent Merkle code. It does not import from `generate.mjs`. Expected size: about 110 lines.
2. **Edits to `generate.mjs`**: one `import { merkleVectors } from './merkle.mjs';` line, a few lines that put `merkle` first, and the replacement of the single `writeFileSync` call by a function that writes through a temporary file. No existing value, no existing test case and no existing line of the generation logic changes. Expected size after the edit: about 285 lines, so close to the limit. If it goes over 300, the temporary-file function moves into `merkle.mjs` or a second helper.

#### Putting `merkle` first without touching existing values

```js
const output = { merkle: merkleVectors(), ...vectors };   // merkle first, then the existing keys in their order
const text = JSON.stringify(output, null, 2);              // same call as today: 2 spaces, no trailing newline
```

JavaScript keeps string keys in insertion order, so `output` has the keys `merkle`, `leaf_tests`, `node_test`, `empty_root`, `reject_tests`. The spread copies the existing values by reference, so they serialise to the same text as before. The serialised file starts with `{` and then the new block. Every existing line stays exactly where it was relative to its neighbours. The first line `{` is unchanged, the added block ends with `},`, and the old second line `  "leaf_tests": [` follows it. `git diff` shows only added lines (MRK-7.15). If `merkle` were the last key, the old last line `  ]` would become `  ],` and show as a changed line, which is why the key goes first (D3). The trailing newline must stay absent, because adding one would change the last line `}`.

#### Independent Merkle code

```js
import crypto from 'crypto';
const sha256 = (...parts) => crypto.createHash('sha256').update(Buffer.concat(parts)).digest(); // Buffer
const leafHash = (text) => sha256(Buffer.from([0x00]), Buffer.from(text, 'utf8'));
const nodeHash = (l, r) => sha256(Buffer.from([0x01]), l, r);
const EMPTY = sha256();                                    // SHA-256 of the empty string

function splitPoint(n) { let k = 1; while (k * 2 < n) k *= 2; return k; }  // n >= 2; by doubling, not bit tricks

function mth(leaves) {                                      // RFC 6962 section 2.1
  if (leaves.length === 0) return EMPTY;
  if (leaves.length === 1) return leaves[0];
  const k = splitPoint(leaves.length);
  return nodeHash(mth(leaves.slice(0, k)), mth(leaves.slice(k)));
}
function path(m, leaves) {                                  // PATH
  if (leaves.length <= 1) return [];
  const k = splitPoint(leaves.length);
  return m < k ? [...path(m, leaves.slice(0, k)), mth(leaves.slice(k))]
               : [...path(m - k, leaves.slice(k)), mth(leaves.slice(0, k))];
}
function subproof(m, leaves, b) {                           // SUBPROOF
  const n = leaves.length;
  if (m === n) return b ? [] : [mth(leaves)];
  const k = splitPoint(n);
  return m <= k ? [...subproof(m, leaves.slice(0, k), b), mth(leaves.slice(k))]
                : [...subproof(m - k, leaves.slice(k), false), mth(leaves.slice(0, k))];
}
```

The splitting rule is deliberately written a different way from the Rust one (doubling against highest-bit), so one wrong idea cannot sit on both sides. Hashes are `Buffer` values and are turned into text only when the output object is built, with `buf.toString('hex')`. Node writes lowercase hex, so every hash is 64 lowercase hex characters (MRK-7.6) with no further step.

The generator checks the requirement prefixes (MRK-7.7 to MRK-7.12) after building the values and before returning. On a mismatch it throws an error that names the differing value, and `generate.mjs` exits non-zero without writing. This is a second guard next to the Rust test (MRK-7.13), and the prefix table in the generator is copied from the requirements, never from the output (MRK-7.14).

#### Safe write (MRK-7.17)

```js
function writeAtomically(file, text) {
  const tmp = file + '.tmp';
  try {
    fs.writeFileSync(tmp, text);
    fs.renameSync(tmp, file);        // atomic on the same filesystem
  } catch (err) {
    try { fs.unlinkSync(tmp); } catch {}
    console.error(`error: could not write ${file}: ${err.message}`);
    process.exit(1);                 // non-zero, existing file untouched
  }
}
```

All values are computed in memory before any file is touched, so an error in the Merkle code also leaves `vectors.json` as it was.

#### Idempotence (MRK-7.16)

The generator reads nothing from disk, uses no clock and no random source, and every collection has a fixed order. Two runs produce the same text. The existing generator already has this property for its own sections, and the new section adds none that break it.

## Data Models

### In-memory types

| Type | Fields | Invariant |
|------|--------|-----------|
| `Hash` | `[u8; 32]` | Output of `leaf_hash`, `node_hash` or `empty_root`, or any 32 bytes supplied by a caller. |
| `MerkleTree` | `leaves: Vec<Hash>` (private) | Leaf `i` is the hash of the revision with journal position `i`. Leaves are only appended, never changed or removed. |
| `Frontier` | `size: u64`, `edge: Vec<Hash>` (both private) | `edge.len() == size.count_ones()`. The edge is ordered from the largest perfect subtree to the smallest. Fields are private, so only `empty`, `push`, `from_parts` and `from_leaves` can set them, and all four keep the invariant. |
| `InclusionProof` | `leaf_index`, `tree_size`, `path` (all `pub`) | None enforced. A forged or damaged proof is a normal input for the verifier. |
| `ConsistencyProof` | `old_size`, `new_size`, `path` (all `pub`) | None enforced, for the same reason. |

The leaf hash of a revision is computed by the caller with `kyrbeis_hash::leaf_hash`. This module never sees a revision.

### Vector shape: the `merkle` section

The section is the first key of the top-level object. Keys are snake_case. Hashes are 64 lowercase hex characters. Sizes and indices are JSON integers.

```json
{
  "merkle": {
    "leaves": [
      { "input": "leaf-0", "leaf_hash": "305df59f..." },
      { "input": "leaf-1", "leaf_hash": "..." }
    ],
    "roots": [
      { "tree_size": 1, "root": "..." },
      { "tree_size": 2, "root": "60a53eed..." }
    ],
    "inclusion_proofs": [
      { "leaf_index": 3, "tree_size": 7, "path": ["fca89f57...", "60a53eed...", "8eae6bd3..."], "root": "0b007fb9..." },
      { "leaf_index": 6, "tree_size": 7, "path": ["985bb5d3...", "bdd1c5ff..."], "root": "0b007fb9..." }
    ],
    "consistency_proofs": [
      { "old_size": 4, "new_size": 7, "path": ["8eae6bd3..."], "old_root": "bdd1c5ff...", "new_root": "0b007fb9..." },
      { "old_size": 3, "new_size": 7, "path": ["fca89f57...", "f7683632...", "60a53eed...", "8eae6bd3..."], "old_root": "...", "new_root": "0b007fb9..." }
    ]
  },
  "leaf_tests": [ ... existing, unchanged ... ]
}
```

Counts are fixed by MRK-7: seven entries in `leaves` (indices 0 to 6, in order), seven in `roots` (tree sizes 1 to 7, in order), exactly two inclusion proofs and exactly two consistency proofs. The `input` is the plain ASCII string (`leaf-0` to `leaf-6`), and `leaf_hash` is `leaf_hash` of its UTF-8 bytes. The ellipses above are only shorthand in this document. The file holds full 64-character values, and the tests compare all 64 characters.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

PBT applies here. The module is made of pure functions over arbitrary hash lists and arbitrary sizes. The input space is large, and the behaviour has round-trip, invariant and error-condition shapes. Structural rules (MRK-6) and the generator output (MRK-7) are not properties and are covered in the Testing Strategy.

The prework merged related criteria. The model-based root property covers MRK-1.3, 1.4, 1.6 and 1.7. One completeness property per proof kind covers MRK-2.1, 2.2, 2.6, 2.8, 2.10 and 2.11. The root-mismatch rules MRK-4.7 and 4.8 are shown by the soundness properties 4 and 6. The frontier rules MRK-5.1, 5.3, 5.4, 5.7, 5.8 and 5.11 are one property.

### Property 1: Root agrees with an independent model, however the tree is built

For any list of leaf hashes of length 300 and any size from 0 to 300 (biased towards small sizes and towards sizes around powers of two), `root_at(size)` equals the root computed by the RFC 9162 section 2.1.2 stack algorithm over the first `size` leaves, `root_at(0)` equals `empty_root()`, and for size 1 the root equals the first leaf hash byte for byte. A tree built with `from_leaves` equals a tree built with `new` followed by `push` of each leaf in order, and both report `size()` equal to the number of leaves.

**Validates: Requirements MRK-1.3, MRK-1.4, MRK-1.6, MRK-1.7**

### Property 2: Flipping one bit of a leaf hash changes the root

For any list of 1 to 300 leaf hashes, every leaf index in the list and every one of the 256 bits of that leaf hash, flipping that bit gives a different root. The check recomputes the root from the flipped leaf along the inclusion path of the original tree (the sibling hashes are untouched by the flip, so that recomputation is the root of the flipped tree), and a few sampled pairs per case are recomputed again in full with `from_leaves` and `root_at`.

**Validates: Requirements MRK-1.8**

### Property 3: Generated inclusion proofs verify and stay short

For any list of leaf hashes, any tree size from 1 to 300 and any leaf index below it, `inclusion_proof(leaf_index, tree_size)` carries the given `leaf_index` and `tree_size`, its path has at most `ceil(log2(tree_size))` hashes (an empty path when the size is 1), and `verify_inclusion` returns true for the leaf hash at that index, the proof and `root_at(tree_size)`.

**Validates: Requirements MRK-2.1, MRK-2.6, MRK-2.10**

### Property 4: An inclusion proof does not verify another leaf

For any list of leaf hashes, any tree size from 2 to 300, any leaf index `i` below it and any other index `j` below it with a different leaf hash, `verify_inclusion` returns false for the leaf hash at `j` with the proof for `i` and `root_at(tree_size)`.

**Validates: Requirements MRK-2.7, MRK-4.7**

### Property 5: Generated consistency proofs verify

For any list of leaf hashes, any `new_size` from 1 to 300 and any `old_size` from 1 to `new_size`, `consistency_proof(old_size, new_size)` carries both sizes, `verify_consistency` returns true for `root_at(old_size)`, `root_at(new_size)` and the proof, and the path is empty exactly when `old_size == new_size`.

**Validates: Requirements MRK-2.2, MRK-2.8, MRK-2.11**

### Property 6: A consistency proof does not verify a changed old journal

For any list of leaf hashes, any `new_size` from 1 to 300, any `old_size` from 1 to `new_size` and any leaf index inside `old_size`, flipping one bit of that leaf hash in the old prefix gives an old root for which `verify_consistency`, given the original proof and the original root at `new_size`, returns false.

**Validates: Requirements MRK-2.9, MRK-4.8**

### Property 7: The verifiers return false, never panic, on arbitrary input

For any `tree_size`, `leaf_index`, `old_size` and `new_size` from 0 to `u64::MAX` (biased towards 0, 1, 2, 63, 64, `2^63` and the largest values), any path of 0 to 1,000 arbitrary hashes and any arbitrary 32-byte leaf hash and roots, `verify_inclusion` and `verify_consistency` return a `bool` without panicking. When the sizes or the path length rule a valid proof out (tree size 0, index at or above size, old size 0, old size above new size, more than 65 hashes), the result is false. For arbitrary hashes with no relation to the sizes, the result is also false, because accepting one would need a SHA-256 collision, with the single exception that two equal roots, equal sizes and an empty path are accepted by design and are excluded from the draw.

**Validates: Requirements MRK-4.1, MRK-4.2, MRK-4.3, MRK-4.4, MRK-4.5, MRK-4.6, MRK-4.14**

### Property 8: Argument errors do not depend on the number of leaves

For any leaf count `c` from 0 to 40 and any arguments `a` and `b` from 0 to 45:

- `inclusion_proof(a, b)` returns `IndexOutOfRange` when `a >= b`, otherwise `SizeOutOfRange` when `b > c`, otherwise a proof.
- `consistency_proof(a, b)` returns `InvalidRange` when `a == 0` or `a > b`, otherwise `SizeOutOfRange` when `b > c`, otherwise a proof.
- `root_at(a)` returns `SizeOutOfRange` when `a > c`, otherwise a root.
- For every `a` and `b`, the `IndexOutOfRange` and `InvalidRange` outcomes are the same for every `c`.
- A call that returns an error returns no proof and no root, and leaves the tree equal to a copy built the same way.

**Validates: Requirements MRK-1.5, MRK-3.1, MRK-3.2, MRK-3.3, MRK-3.4, MRK-3.5, MRK-3.6, MRK-3.7, MRK-3.10**

### Property 9: The frontier root equals the tree root at every size

For any list of 300 leaf hashes and any size from 1 to 300, pushing the first `size` leaves one at a time into `Frontier::empty()` gives a Frontier whose size is `size`, whose edge has one hash per set bit of `size`, largest subtree first, and whose root equals `root_at(size)`. Rebuilding it with `Frontier::from_parts(size, edge)` gives an equal Frontier with the same root. `MerkleTree::frontier()` on the tree of `size` leaves is equal to the pushed Frontier, and the tree is unchanged afterwards.

**Validates: Requirements MRK-5.1, MRK-5.3, MRK-5.4, MRK-5.7, MRK-5.8, MRK-5.11**

### Property 10: `from_parts` accepts exactly the right number of hashes

For any `size` from 0 to `u64::MAX` and any list of 0 to 70 hashes, `Frontier::from_parts(size, hashes)` returns a Frontier with that size and that edge when the list length equals the number of set bits of `size`, and returns `MerkleError::InvalidFrontier` otherwise. Size 0 with an empty list is accepted.

**Validates: Requirements MRK-5.5, MRK-5.6**

## Error Handling

### The error type

`MerkleError` has exactly four variants. `Display` and `std::error::Error` are written by hand. `Display` is one `match` with a fixed text per variant. `Error` is an empty `impl`, since `Debug` and `Display` are enough and there is no source error.

| Variant | Returned when | Display text |
|---------|---------------|--------------|
| `IndexOutOfRange` | `inclusion_proof` is called with `leaf_index >= tree_size`, including `tree_size == 0` | `leaf index is not below the tree size` |
| `SizeOutOfRange` | A size is above the number of leaves (`root_at`, `inclusion_proof`, `consistency_proof`), or `Frontier::push` is called at size `u64::MAX` | `size is out of range: more than the leaves held, or past the largest tree size` |
| `InvalidRange` | `consistency_proof` is called with `old_size == 0` or `old_size > new_size` | `old size must be at least 1 and no more than the new size` |
| `InvalidFrontier` | `Frontier::from_parts` gets a hash count different from the number of set bits of the size | `frontier edge length does not match the number of set bits in the size` |

The four texts are non-empty and differ from each other (MRK-3.11). A test compares every pair.

### Precedence (decision D1)

Each generator runs its checks in this order, and the first failure is the result:

| Call | 1. Argument-only checks | 2. Size against the leaf count |
|------|-------------------------|--------------------------------|
| `inclusion_proof(i, n)` | `i >= n` gives `IndexOutOfRange` | `n > leaves` gives `SizeOutOfRange` |
| `consistency_proof(a, b)` | `a == 0 \|\| a > b` gives `InvalidRange` | `b > leaves` gives `SizeOutOfRange` |
| `root_at(n)` | none | `n > leaves` gives `SizeOutOfRange` |

The argument-only outcome does not depend on how many leaves the tree has. `inclusion_proof(5, 3)` on a tree of 2 leaves is `IndexOutOfRange`, and `consistency_proof(0, 9)` on a tree of 2 leaves is `InvalidRange` (MRK-3.7). A failed call never changes the tree, because all of these methods take `&self`.

### What never returns an error

The verifiers return `bool`. A bad size, a bad index, a path of the wrong length or a hash mismatch is `false`. `Frontier::empty`, `Frontier::root`, `Frontier::size`, `Frontier::edge`, `MerkleTree::push`, `MerkleTree::size` and `MerkleTree::frontier` cannot fail.

### What the module cannot detect

The module cannot tell whether a leaf hash is the hash of a real revision, whether the frontier hashes handed to `from_parts` are the right ones, or whether the root handed to a verifier came from a trustworthy digest. Those checks belong to verification of stored data, which is a later feature.

## Dependencies and Workspace

### Crate dependencies

`skeleton/crates/kyrbeis-ledger/Cargo.toml`:

```toml
[package]
name = "kyrbeis-ledger"
version = "0.1.0"
edition.workspace = true

[dependencies]
kyrbeis-hash = { path = "../kyrbeis-hash" }

[dev-dependencies]
hex = "0.4"
proptest = "1.0"
serde_json = "1.0"
```

These versions match `kyrbeis-hash`, so `Cargo.lock` gains the `kyrbeis-ledger` entry and no new third-party package. `kyrbeis-hash` is the only production dependency and `proptest`, `hex` and `serde_json` are the only development dependencies (MRK-6.5). `sha2` is not a dependency of this crate, which backs the rule that the module hashes only through the kernel (MRK-6.1).

### The workspace root `Cargo.toml`

The root file is:

```toml
[workspace]
resolver = "3"
members = ["skeleton/crates/*"]

[workspace.package]
edition = "2024"
```

The glob `skeleton/crates/*` already matches `skeleton/crates/kyrbeis-ledger` as soon as the directory has a `Cargo.toml`. **No change to the root `Cargo.toml` is required.** The only workspace-level change is the new `kyrbeis-ledger` entry that Cargo writes into `Cargo.lock`, which is committed with the crate.

### One optional change, only if a measured run needs it

The heaviest properties (see "Cost" below) spend nearly all their time in SHA-256. In a debug build the `sha2` crate is unoptimised. If the measured run of `cargo test -p kyrbeis-ledger` is too slow, the standard remedy is an optimisation override for that one dependency in the root file:

```toml
[profile.dev.package.sha2]
opt-level = 3
```

Adopted after task 11.1 measured it: the properties file took about 205 s in a debug build without the override, and the bit-flip property alone about 62 s with it.

## Testing Strategy

The module is pure, so both example tests and property tests apply. Example tests fix the values that must never move (vectors, boundaries, error texts). Property tests cover the large input spaces. The property library is `proptest`, which the workspace already uses.

### The six test files

| File | Covers | Contents |
|------|--------|----------|
| `tests/merkle_vectors.rs` | MRK-7.2 to 7.14, 7.18 to 7.21 | Reads the `merkle` section from `vectors.json`. Rebuilds each test leaf from its input string with `leaf_hash`. Compares every leaf hash, root and proof path with all 64 hex characters. Checks each proof with the verifiers. Checks the 8-character prefixes named in MRK-7.7 to 7.12. Failure messages name the leaf index, tree size or proof sizes. |
| `tests/merkle_rules.rs` | MRK-1.1 to 1.7, 1.9, 3.8, 3.11, 5.2, 5.3, 5.5, 5.9, 5.12, 6.12 | Named examples for the error type, the root and the frontier: `Display` texts, `Box<dyn Error>` conversion, empty root, single-leaf root, `root_at` at 0, at the leaf count and above it, `from_leaves` against `new` plus `push`, `size`, `from_parts` too few and too many, size 0, size-1 frontier root, `push` at `u64::MAX`. |
| `tests/merkle_proof_rules.rs` | MRK-2.1, 2.2, 2.10, 2.11, 3.1 to 3.7, 3.9, 3.10, 4.2 to 4.13 | Proof-generation errors and the verifier examples. Added by the user's decision (X6) so that `merkle_rules.rs` stays under 300 lines. Named examples: every boundary in MRK-3.9 and the two precedence examples, `inclusion_proof` carrying its arguments, the path length bound for sizes 1 to 64, the empty path for `consistency_proof(m, m)`, the equal-size consistency cases, the two consistency false cases. Exhaustive loops: the error grid of Property 8 (leaf counts 0 to 40, arguments 0 to 45, checked against an oracle written from the rules in MRK-3), and the MRK-4.12 sweep over tree sizes 1 to 64 with all four mutations and the Path edits. |
| `tests/merkle_properties.rs` | MRK-1.3 to 1.8, 2.6, 2.8, 2.10, 2.11, 5.3 to 5.8 | Properties 1, 2, 3, 5, 9 and 10, each in a `proptest!` block with `cases: 256`. |
| `tests/merkle_more_properties.rs` | MRK-2.7, 2.9, 4.1 to 4.8, 4.14 | Properties 4, 6 and 7, each in a `proptest!` block with `cases: 256`. Added by the user's decision (X6) so that `merkle_properties.rs` stays under 300 lines. It has its own `config()` (persisting to `tests/regressions/merkle_more_properties.txt`) and its own copies of the generators and helpers it needs. |
| `tests/merkle_sweeps.rs` | MRK-2.6, 2.7, 2.8, 2.9, 2.10, 2.11 | Deterministic sweeps as plain `#[test]` functions, no `proptest!`, each tagged `// proves MRK-2`. Property 3 over every tree size 1 to 300 and every leaf index, and Property 5 over every pair `1 <= old <= new <= 300`. Property 4 over every tree size 2 to 64 and every pair of different indices, and Property 6 over every pair `1 <= old <= new <= 64` and every leaf index below `old`; these two are exhaustive only up to size 64 and sampled by proptest up to 300, because the full range would cost O(n^3) proofs and rebuilds. Added by the user's decision (X6) so that `merkle_properties.rs` and `merkle_rules.rs` stay under 300 lines. It has its own copies of the helpers it needs. |

Property 8 is an exhaustive loop rather than a `proptest!` block, because its whole input space (41 leaf counts by 46 by 46 argument values for each of three calls) is small enough to enumerate, and enumeration is stronger than sampling. It sits in `merkle_proof_rules.rs` with a `// proves MRK-3` comment above it.

#### Reading `vectors.json` (decision X5)

`tests/merkle_vectors.rs` uses `include_str!("../../../vectors/vectors.json")`, so a missing or moved file is a compile error and a regenerated file triggers a rebuild. The path is relative to the test file: `tests/` to the crate, to `crates/`, to `skeleton/`. The test parses the whole file with `serde_json::from_str::<serde_json::Value>(include_str!(...))` and takes `["merkle"]`. A parse error or a missing key panics with a message, which fails the test. `hex::decode` turns each hash string into bytes.

### Test-first order (MRK-6.12)

Each step ends with a run that is expected to fail, and the failure is read before moving on.

1. Add `merkle.mjs` and the `generate.mjs` edits. Run `node skeleton/vectors/generate.mjs`. The generator's own prefix check is its test. Confirm with `git diff` that only added lines appear.
2. Create the crate with `Cargo.toml` and the file list, each public item present with its final signature and a placeholder body. The placeholder bodies are deliberate wrong answers or a stop, never an `unwrap`. This makes the tests compile.
3. Write `merkle_vectors.rs`, `merkle_rules.rs`, `merkle_proof_rules.rs`, `merkle_properties.rs`, `merkle_more_properties.rs` and `merkle_sweeps.rs`. Run `cargo test -p kyrbeis-ledger`. The run must show the tests failing. A compile error does not count as a failing test.
4. Replace the placeholders, in dependency order: `error.rs`, `verify.rs`, `frontier.rs`, `tree.rs`. Run the tests after each file.
5. When all tests pass, run the structural checks below. The grep for `todo!`, `unimplemented!` and `panic!` must print nothing, which proves that no placeholder is left.

### Property test configuration

Every `proptest!` block uses:

```rust
ProptestConfig {
    cases: 256,
    failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
        "tests/regressions/merkle_properties.txt",
    ))),
    ..ProptestConfig::default()
}
```

This is the same form that `kyrbeis-hash` uses (`FileFailurePersistence::Direct`). Cargo runs integration tests from the crate directory, so the path resolves to `skeleton/crates/kyrbeis-ledger/tests/regressions/merkle_properties.txt`. proptest writes one `cc <seed>` line per failing case, and the file is committed. Every counterexample seed stays there. A failure that is a real bug in the module also gets a bugfix spec (testing steering). `tests/merkle_more_properties.rs` uses the same block with `FileFailurePersistence::Direct("tests/regressions/merkle_more_properties.txt")`.

The line directly above each property test is `// proves MRK-<n>`, naming the requirement. Each block also carries the tag `// Feature: merkle-proofs, Property <n>: <title>`, and the `// proves` line sits closest to the test.

### Generators

```rust
// 300 arbitrary leaf hashes, built into ONE MerkleTree per case.
fn leaves() -> impl Strategy<Value = Vec<[u8; 32]>> {
    prop::collection::vec(any::<[u8; 32]>(), 300)
}

// A tree size from 1 to 300, biased: small sizes find most shape bugs, sizes around
// powers of two are where the split point changes, and the full range is still drawn.
fn size() -> impl Strategy<Value = usize> {
    prop_oneof![
        3 => 1usize..=64,
        2 => prop::sample::select(vec![
            1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65,
            127, 128, 129, 255, 256, 257, 299, 300,
        ]),
        2 => 1usize..=300,
    ]
}

// Sizes for the verifier property: full u64 range with the edges over-represented.
fn wide_size() -> impl Strategy<Value = u64> {
    prop_oneof![
        1 => Just(0u64), 1 => Just(1u64), 1 => Just(u64::MAX), 1 => Just(1u64 << 63),
        2 => 0u64..=70, 3 => any::<u64>(),
    ]
}
```

All sizes in the tree-size properties stay inside 1 to 300 (MRK-6.10). Size 0 appears only in Property 1 (`root_at(0)`) and in the error grid.

### How 300 leaves stay cheap

Each case builds one `MerkleTree` from the 300 leaves and keeps it. Every query uses the prefix API of the tree itself: `root_at(size)`, `inclusion_proof(i, size)` and `consistency_proof(old, new)` are all answered from the same 300 leaves. The test does not rebuild a tree per size. There are two exceptions. Property 6 needs a tree of a changed old prefix and builds it with `from_leaves` on a copy of that prefix. Property 9 compares `MerkleTree::frontier()` with the pushed Frontier at every size, so it builds a tree from each prefix of the leaves (about 45,000 `node_hash` calls for the 300 prefixes).

### Cost

These are operation counts from the algorithms, not timings. `node_hash` calls are the unit, and one call hashes 65 bytes, so two SHA-256 blocks. Timings go into the build journal after a real run.

- One `inclusion_proof` or `consistency_proof` for a tree of `n` leaves costs at most `n - 1` `node_hash` calls, because the sibling subtrees partition the other leaves and a subtree of `s` leaves costs `s - 1`.
- A verifier call runs at most 65 loop iterations. An inclusion iteration makes one `node_hash` call and a consistency iteration makes at most two, so a call costs at most 65 and 130 `node_hash` calls respectively, and about `ceil(log2 n)` and `2 * ceil(log2 n)` for a proof that fits its sizes.
- Generating the proofs for every index at one size `n` costs at most `n * (n - 1)` calls: 89,700 at `n = 300`. Averaged over a uniform draw from 1 to 300 that is about 30,000 per case, and 256 cases would be about 7.7 million calls. The biased `size()` draws smaller sizes more often, so the real figure is lower.
- Property 4 verifies every pair `(i, j)` once the proofs exist: at most `n * n` verifier calls, each at most `ceil(log2 n)` hashes, so at most about 810,000 `node_hash` calls at `n = 300`.
- Property 2 (all leaves, all 256 bits) is the largest. It runs `n * 256` verifier calls, each at most `ceil(log2 n)` hashes: at most 691,200 calls at `n = 300`, and about 309,000 on average over a uniform draw. Over 256 uniform cases that is about 79 million calls. This is the figure to measure first.
- Property 6 builds one tampered old prefix per leaf inside `old_size`, at most `old_size - 1` calls each, so at most about 90,000 calls per case.
- The frontier property is 300 pushes (about 300 calls in total) plus one `root_at` per size (at most 300 times `n - 1`, about 45,000 calls).

Property 2 is the one place where the literal reading of MRK-1.8 (every leaf, every bit, at least 256 cases) costs far more than the rest. The design keeps it literal. If the measured time for that one test is too long to run on every commit, the fix is a requirements change that samples leaf positions (for example all 256 bits of 8 leaf indices per case, including the first and the last), made openly and not by a quiet reduction in the test. The `sha2` override above is the other lever.

### Structural checks (MRK-6, run from the repository root)

```bash
# Exact file list of the crate (MRK-6.6); compare with the list in "Crate layout".
find skeleton/crates/kyrbeis-ledger -type f | sort

# No file over 300 lines (MRK-6.9). Prints nothing when the rule holds.
find skeleton/crates/kyrbeis-ledger -type f -exec wc -l {} + | awk '$1 > 300 && $2 != "total"'

# Forbidden patterns in src (MRK-6.1 to 6.4). Each command must print nothing.
grep -rnE 'unwrap\(|expect\(|unsafe|\bf32\b|\bf64\b|\.clone\(\)|to_vec|\.collect|\bas +(u|i)(8|16|32|64|128|size)\b|todo!|unimplemented!|panic!' skeleton/crates/kyrbeis-ledger/src
grep -rnE 'sha2|Sha256|Hasher|async|await|static mut|Mutex|OnceLock|Atomic|std::(fs|net|env|time|io|process)|rand' skeleton/crates/kyrbeis-ledger/src

# lib.rs and merkle/mod.rs hold only declarations and re-exports (MRK-6.7). Must print nothing.
grep -nE '\b(fn|struct|enum|const|static|impl|type)\b|#\[test\]' \
  skeleton/crates/kyrbeis-ledger/src/lib.rs skeleton/crates/kyrbeis-ledger/src/domain/merkle/mod.rs

# Dependencies (MRK-6.5): only kyrbeis-hash in normal, only hex, proptest and serde_json in dev.
cargo tree -p kyrbeis-ledger -e normal --depth 1
cargo tree -p kyrbeis-ledger -e dev --depth 1

# Each property test has its tag line (MRK-6.11): compare the two counts.
for f in merkle_properties merkle_more_properties; do
  grep -c 'proptest!' skeleton/crates/kyrbeis-ledger/tests/$f.rs
  grep -c '// proves MRK-' skeleton/crates/kyrbeis-ledger/tests/$f.rs
done
```

Comment text counts for the grep, so comments in `src` avoid the listed words (for example "async" and "rand"). `unwrap_or` and `unwrap_or_else` do not match `unwrap\(`, so they are allowed, as the code above uses them. A hit on `as ` in an import such as `use x as y` is reviewed by hand; the pattern only matches a cast to a numeric type.

### Verification commands (MRK-6.13, MRK-7.15, MRK-7.16)

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # also reruns the kyrbeis-hash vectors against the new vectors.json

node skeleton/vectors/generate.mjs
git diff --numstat skeleton/vectors/vectors.json   # removed column must be 0 (MRK-7.15)
cp skeleton/vectors/vectors.json /tmp/vectors.first
node skeleton/vectors/generate.mjs
cmp skeleton/vectors/vectors.json /tmp/vectors.first   # byte-identical on the second run (MRK-7.16)
```

`pnpm -r test` does not apply yet: there is no TypeScript package in this feature. The TypeScript implementation will be checked against the same `merkle` vectors in its own feature.

The write-failure behaviour (MRK-7.17) is checked by hand once: make the target unwritable, run the generator, and confirm a non-zero exit, the printed `could not write` line and an unchanged `vectors.json`.

### Existing `kyrbeis-hash` tests

`kyrbeis-hash/tests/vectors.rs` deserialises `vectors.json` with `serde_json` into a `Vectors` struct that names four fields (`leaf_tests`, `node_test`, `empty_root`, `reject_tests`) and does not use `deny_unknown_fields`. Serde ignores the new first key `merkle`, and the position of a key does not matter to it. `cargo test --workspace` reruns those tests against the regenerated file, which confirms that no existing value moved (MRK-7.15). If a later change adds `deny_unknown_fields` to that struct, it must also name `merkle`.

## Traceability

| Requirement | Heading in `requirements.md` | Covered by |
|-------------|------------------------------|------------|
| MRK-1 | Tree root | Property 1, Property 2, Property 8 (`root_at`); examples for MRK-1.9 |
| MRK-2 | Proof generation and verification algorithms | Properties 3 to 6; Algorithms (PATH, SUBPROOF, RFC 9162 verification) |
| MRK-3 | Errors when generating roots and proofs | Property 8; Error Handling; named boundary tests |
| MRK-4 | Verification returns false, never panics | Property 7; Properties 4 and 6; the 1-to-64 sweep; "Why verification never panics" |
| MRK-5 | Frontier | Properties 9 and 10; "Why the frontier is enough"; named examples |
| MRK-6 | Implementation, structure and test constraints | Architecture; Dependencies and Workspace; Structural checks |
| MRK-7 | Merkle vectors | Vector generator; Data Models; `merkle_vectors.rs` |

The headings are unchanged from `requirements.md` (decision D4).

## Scope

This module computes roots, builds proofs and checks them. A proof that checks out against a digest shows that a revision is in the journal that produced the digest, and that a later journal still contains an earlier one. It does not prevent anyone from rewriting history. Until a digest is confirmed by an anchor, nothing outside the database vouches for it. Once a digest is confirmed, a rewrite of the history it covers cannot go without being detected.
