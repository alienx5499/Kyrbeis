# Fixtures

## block-358391.hex

The 80-byte Bitcoin block header at height 358391, as one line of 160 hex characters.

- Block hash (explorer order): `000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319`
- Merkle root (raw header order, header bytes 36..68): `007ee445d23ad061af4a36b809501fab1ac4f2d7e7a739817dd0cbb7ec661b8a`

Sources: the header can be fetched from two independent public explorers, mempool.space and blockstream.info. Both must agree.

## Relation to `confirmed.ots`

`kyrbeis-ots/tests/fixtures/confirmed.ots` (688 bytes) carries a Bitcoin attestation for block 358391.

- The 32-byte merkle root does not appear literally in the file, in either byte order (searched for it). It is the value the file's operation chain computes, so there is no offset for it.
- The Bitcoin attestation tag (`0588960d73d71901`) starts at byte offset 675. It is followed by the length byte `03` and the varint `f7ef15`, which decodes to height 358391.
