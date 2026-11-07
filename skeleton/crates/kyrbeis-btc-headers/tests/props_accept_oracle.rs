//! Property 3: acceptance matches an oracle.

use kyrbeis_btc_headers::accept::accept_header;
use kyrbeis_btc_headers::error::HeaderError;
use kyrbeis_btc_headers::header::block_hash;
use kyrbeis_btc_headers::pow::target;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// Numeric `a <= b` for equal-length big-endian byte strings, byte by byte.
fn le_be(a: &[u8; 32], b: &[u8; 32]) -> bool {
    for i in 0..32 {
        if a[i] != b[i] {
            return a[i] < b[i];
        }
    }
    true
}

/// A header whose bits are easy (about half pass), nearly impossible,
/// mainnet-like, invalid (zero, negative, overflow) or fully random.
fn header_strategy() -> impl Strategy<Value = [u8; 80]> {
    let bits = prop_oneof![
        Just(0x207f_ffffu32),
        Just(0x2000_ffffu32),
        Just(0x1d00_ffffu32),
        Just(0x0000_0000u32),
        Just(0x2080_0001u32),
        Just(0xff7f_ffffu32),
        any::<u32>(),
    ];
    (prop::collection::vec(any::<u8>(), 80), bits).prop_map(|(v, bits)| {
        let mut h = [0u8; 80];
        h.copy_from_slice(&v);
        h[72..76].copy_from_slice(&bits.to_le_bytes());
        h
    })
}

/// Which name to give: the computed hash, a random hash, or the computed
/// hash with one byte changed.
fn named_strategy() -> impl Strategy<Value = (u8, [u8; 32], usize)> {
    (0u8..3, prop::array::uniform32(any::<u8>()), 0usize..32)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_accept_oracle.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // Feature: headers-and-mirror, Property 3
    // proves HDR-3.2
    // proves HDR-3.3
    // proves HDR-3.6
    #[test]
    fn acceptance_matches_oracle(h in header_strategy(), n in named_strategy()) {
        let computed = block_hash(&h);
        let (mode, random, idx) = n;
        let named = match mode {
            0 => computed,
            1 => random,
            _ => {
                let mut x = computed;
                x[idx] ^= 0x01;
                x
            }
        };
        let bits = u32::from_le_bytes([h[72], h[73], h[74], h[75]]);

        let expected = if named != computed {
            Err(HeaderError::HashMismatch)
        } else {
            match target(bits) {
                Err(e) => Err(e),
                Ok(t) if le_be(&computed, &t) => Ok(()),
                Ok(_) => Err(HeaderError::BadPow),
            }
        };

        let got = accept_header(&h, &named);
        match (got, expected) {
            (Ok(b), Ok(())) => {
                prop_assert_eq!(b.block_hash, computed);
                prop_assert_eq!(&b.merkle_root[..], &h[36..68]);
            }
            (Err(g), Err(e)) => prop_assert_eq!(g, e),
            (g, e) => prop_assert!(false, "mismatch: got {:?}, oracle {:?}", g.map(|_| ()), e),
        }
    }
}
