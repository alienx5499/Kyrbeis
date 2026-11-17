// Vectors added by the hardening work (H10). Entries here are only ever appended;
// the guard test (vectors.guard.test.mjs) pins the original entries.

const DOC = '01920000-0000-7000-8000-000000000001';

function preimage(seq, data, overrides = {}) {
    return {
        v: 1,
        ledger: 'demo',
        seq,
        block_height: seq,
        table: 'invoices',
        document_id: DOC,
        version: 0,
        op: 'put',
        meta: { actor: 'clerk-1', reason: null, at: '2026-11-01T00:00:00Z' },
        data,
        ...overrides
    };
}

// serde cannot parse a lone surrogate escape, so the file carries this marker and the
// TypeScript test swaps it for "\ud800" before parsing the preimage.
export const LONE_SURROGATE_MARKER = '{{U+D800}}';

export function extraLeafTests() {
    return [
        {
            // Decomposed key "cafe" + U+0301 must come out as the NFC key "café".
            name: 'nfc-normalised-keys',
            group: 'canonical',
            preimage: preimage(4, { ['cafe\u0301']: 1, plain: 2 })
        },
        {
            // U+FF5E sorts before U+1F600 by code point but after it by UTF-16 code units.
            name: 'utf16-key-order',
            group: 'canonical',
            preimage: preimage(5, { '\uff5e': 1, '\ud83d\ude00': 2, z: 3 })
        },
        {
            name: 'max-safe-integer',
            group: 'numbers',
            preimage: preimage(6, { max: 9007199254740991, min: -9007199254740991 })
        },
        {
            name: 'negative-integers',
            group: 'numbers',
            preimage: preimage(7, { delta: -5, total_paisa: '-11800000', zero: 0 })
        },
        {
            name: 'empty-and-nested',
            group: 'canonical',
            preimage: preimage(8, {
                a: {},
                b: [],
                c: { x: [{}, [[]], { y: { z: [1, 2, { w: null }] } }] }
            })
        },
        {
            name: 'string-escapes',
            group: 'strings',
            preimage: preimage(9, {
                s: 'q"\\/\b\f\n\r\t\u0001\u001f\u007f\u00e9\ud83d\ude00'
            })
        }
    ];
}

export function extraRejectTests() {
    return [
        {
            name: 'invalid-document-id',
            preimage: preimage(0, { n: 1 }, { document_id: '01920000-0000-7000-8000-00000000000A' }),
            expected_error: 'InvalidDocumentId'
        },
        {
            name: 'data-on-delete',
            preimage: preimage(0, { n: 1 }, { op: 'delete' }),
            expected_error: 'DataOnDelete'
        },
        {
            name: 'missing-data-on-put',
            preimage: preimage(0, null),
            expected_error: 'MissingDataOnPut'
        },
        {
            // "é" (U+00E9) and "e" + U+0301 are the same key after NFC.
            name: 'duplicate-key-after-nfc',
            preimage: preimage(0, { '\u00e9': 1, ['e\u0301']: 2 }),
            expected_error: 'DuplicateKeyAfterNormalization'
        },
        {
            name: 'invalid-string',
            preimage: preimage(0, { s: LONE_SURROGATE_MARKER }),
            expected_error: 'InvalidString',
            only: 'ts'
        }
    ];
}
