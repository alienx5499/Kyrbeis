# OpenTimestamps fixtures

Status: **SUPPLIED.** Both proofs are the OpenTimestamps client's own published examples. Tests that need a fixture still skip with a message if its file or constant is absent.

## Files expected in this folder

| File | What it is |
| --- | --- |
| `pending.ots` | A real `.ots` proof for a known sha256 that carries only pending attestations (calendar URLs, no Bitcoin block yet). |
| `confirmed.ots` | A real `.ots` proof that carries a Bitcoin block header attestation. It may be for the same or a different sha256 than `pending.ots`. |

## Constants to fill in (`tests/common/mod.rs`)

| Constant | Meaning |
| --- | --- |
| `PENDING_SHA256_HEX` | Hex sha256 that `pending.ots` stamps. |
| `CONFIRMED_SHA256_HEX` | Hex sha256 that `confirmed.ots` stamps. |
| `CONFIRMED_BLOCK_HEIGHT` | Bitcoin block height named by the attestation in `confirmed.ots`. |
| `CONFIRMED_MERKLE_ROOT_HEX` | Merkle root of that block's header, in the byte order the verifier compares (state the order below). |

Constants are `Option` values and stay `None` until you fill them in. Fixture-dependent tests skip only when a file or a constant they need is absent.

## How to obtain them

1. Pick a small file and compute its sha256.
2. Stamp it with a public calendar, for example `ots stamp <file>` from the OpenTimestamps client. The resulting `<file>.ots` is the pending proof; save it as `pending.ots`.
3. Wait for Bitcoin confirmation (usually hours), then run `ots upgrade <file>.ots`. Save the upgraded proof as `confirmed.ots`.
4. Alternatively, take a confirmed proof from a published source whose licence permits redistribution.
5. Read the block height from `ots info confirmed.ots`, and the merkle root from the block header on two independent sources (mempool.space and blockstream.info). Use a value only if both agree.

## Sources and licence (to be filled in by the user)

| File or constant | Source | Licence |
| --- | --- | --- |
| `pending.ots` | `examples/incomplete.txt.ots` in github.com/opentimestamps/opentimestamps-client; stamps sha256 `05c4f616…7af9` of `examples/incomplete.txt` | LGPL-3.0 (OpenTimestamps client) |
| `confirmed.ots` | `examples/hello-world.txt.ots` in the same repository; stamps sha256 `03ba204e…b340` of `examples/hello-world.txt` | LGPL-3.0 (OpenTimestamps client) |
| Block height | 358391, read from the Bitcoin attestation inside `confirmed.ots` | public chain data |
| Merkle root | Block 358391 (hash `000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319`): mempool.space and blockstream.info both give `8a1b66ec…5e47e00` | public chain data |

Merkle root byte order: the constant is the explorers' value with its bytes reversed, which is the raw 80-byte header order that OTS attests. `verify_fixtures` requires an exact match in that order.

`confirmed.ots` starts with a ripemd160 step (tag `0x03`), so it also covers that operation.

## Rules

- Keep only public data here: no secrets, keys, or personal paths.
- A proof file is a timestamp of a hash, so the stamped file itself must not be private.
