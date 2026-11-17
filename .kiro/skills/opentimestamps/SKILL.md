---
name: opentimestamps
description: Use when you work on anchoring a Kyrbeis digest to Bitcoin through OpenTimestamps, or on anchor states, upgrades, Bitcoin header checks, or the anchor badges in the console.
---

# OpenTimestamps anchoring in Kyrbeis

An anchor is a public Bitcoin timestamp of a digest. Kyrbeis sends the digest root to public OpenTimestamps calendars. There is no wallet, no key and no coins on our side.

The hashing rules that produce the root are in [.kiro/steering/hashing.md](../../steering/hashing.md). This skill covers what happens after the root exists. For proofs inside the tree see the `rfc6962-proofs` skill.

## Where the code is

- Anchor states and the retry budget: `skeleton/crates/kyrbeis-anchoring/src/domain/state.rs`
- The upgrade command: `skeleton/crates/kyrbeis-anchoring/src/domain/upgrade.rs`
- Submit and upgrade workers: `skeleton/crates/kyrbeis-anchoring/src/app/submit.rs` and `skeleton/crates/kyrbeis-anchoring/src/app/upgrade.rs`
- Calendar proof parsing and checking: `skeleton/crates/kyrbeis-ots/src/parse.rs` and `skeleton/crates/kyrbeis-ots/src/verify.rs`
- Two-source Bitcoin header check: `skeleton/crates/kyrbeis-btc-headers/src/dual.rs`
- Console badge: `skeleton/packages/console-kit/src/components/AnchorBadge.tsx`

## Lifecycle

The code has four states, and a normal anchor passes through these steps:

1. Requested. A digest was written and waits for a worker.
2. Submitted. The worker sent the root to the calendars. The calendars return receipts, and the anchor moves to pending holding those receipts.
3. Pending. The anchor waits. The upgrade worker asks the calendars again for a longer proof. This can take hours.
4. Confirmed at an anchor height. A returned proof reaches a Bitcoin attestation, and the matching Bitcoin block header agrees with it. The anchor stores the anchor height, the block hash and the proof bytes.

The fourth state is failed. Confirmed and failed are final. A failed anchor means the retry budget ran out.

## Rules the upgrade code follows

- It parses and verifies the proof itself. It never trusts an earlier check by a caller.
- The proof's root must equal the anchor's root, or the call is refused with `RootMismatch`.
- Each Bitcoin attestation is compared with a header for that anchor height. If several match, the lowest anchor height wins.
- A refused call leaves the anchor as it was.
- Headers come from two independent public sources, mempool.space and blockstream.info. If they disagree, report the disagreement. Never pick one silently.

## Badges

The console shows the state with a badge:

- The pending badge reads "Anchor pending". It is neutral. It gives no protection yet.
- The confirmed badge reads "Confirmed at block N", with a link to that Bitcoin block. It appears only when the anchor height is a safe integer and the block hash is 64 hex characters, and only when the anchor is for the digest on screen.
- A failed anchor, or an anchor for another digest, shows a failed badge and never the word "Confirmed".

## Wording

Anchor height is the Bitcoin block of confirmation. Ledger height is a block's position in a ledger. Never mix them.

Keep claims honest. Once an anchor is confirmed, history cannot be rewritten without being detected. Before that, the protection window is still open, and a pending anchor gives no such protection. Kyrbeis detects tampering. It does not stop anyone from attempting it, and it makes no claim of absolute permanence.

## Tests

Run `cargo test -p kyrbeis-anchoring -p kyrbeis-ots -p kyrbeis-btc-headers`. Write the failing test first. Calendar answers in tests come from the fixtures under `skeleton/crates/kyrbeis-ots/tests/fixtures`.
