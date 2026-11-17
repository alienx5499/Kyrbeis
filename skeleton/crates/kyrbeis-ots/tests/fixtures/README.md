# OpenTimestamps fixtures

Both proofs are example files published with the OpenTimestamps client. They were added in commit `b9564f9`.

## Sources and licence

| File | Source | Licence |
| --- | --- | --- |
| `pending.ots` | `examples/incomplete.txt.ots` in github.com/opentimestamps/opentimestamps-client. It stamps sha256 `05c4f616a8e5310d19d938cfd769864d7f4ccdc2ca8b479b10af83564b097af9` of `examples/incomplete.txt` and carries only pending attestations. | LGPL-3.0 (OpenTimestamps client repository) |
| `confirmed.ots` | `examples/hello-world.txt.ots` in the same repository. It stamps sha256 `03ba204e50d126e4674c005e04d82e84c21366780af1f43bd54a37816b6ab340` of `examples/hello-world.txt` and carries a Bitcoin attestation. It starts with a ripemd160 step (tag `0x03`), so it also covers that operation. | LGPL-3.0 (OpenTimestamps client repository) |

`.gitkeep` only keeps the folder in git.

## Constants (`tests/common/mod.rs`)

| Constant | Value and source | Licence |
| --- | --- | --- |
| `PENDING_SHA256_HEX` | The sha256 that `pending.ots` stamps (above). | public data |
| `CONFIRMED_SHA256_HEX` | The sha256 that `confirmed.ots` stamps (above). | public data |
| `CONFIRMED_BLOCK_HEIGHT` | 358391, read from the Bitcoin attestation inside `confirmed.ots`. | public chain data |
| `CONFIRMED_MERKLE_ROOT_HEX` | Merkle root of block 358391 (hash `000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319`). mempool.space and blockstream.info both give `8a1b66ec...5e47e00`. | public chain data |

Merkle root byte order: the constant is the explorers' value with its bytes reversed, which is the raw 80-byte header order that OTS attests. `verify_fixtures` requires an exact match in that order.

The git history does not record where the files were downloaded from beyond the paths named above. The licence is the one the OpenTimestamps client repository states, as written in the earlier version of this file.

## Rules

- Keep only public data here: no secrets, keys, or personal paths.
- A proof file is a timestamp of a hash, so the stamped file itself must not be private.
