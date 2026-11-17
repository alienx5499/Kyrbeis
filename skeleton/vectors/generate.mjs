#!/usr/bin/env node
import fs from 'fs';
import { extraLeafTests, extraRejectTests } from './extra.mjs';
import { canonicalJSON, emptyRoot, leafHash, nodeHash } from './hashes.mjs';
import { merkleVectors } from './merkle.mjs';


// Test cases
const testCases = {
    leaf_tests: [
        {
            name: 'single-put',
            preimage: {
                v: 1,
                ledger: 'demo',
                seq: 0,
                block_height: 0,
                table: 'invoices',
                document_id: '01920000-0000-7000-8000-000000000001',
                version: 0,
                op: 'put',
                meta: {
                    actor: 'clerk-1',
                    reason: null,
                    at: '2026-11-01T00:00:00Z'
                },
                data: {
                    number: 'INV-1',
                    total_paisa: '11800000'
                }
            }
        },
        {
            name: 'delete',
            preimage: {
                v: 1,
                ledger: 'demo',
                seq: 1,
                block_height: 1,
                table: 'invoices',
                document_id: '01920000-0000-7000-8000-000000000001',
                version: 1,
                op: 'delete',
                meta: {
                    actor: 'clerk-1',
                    reason: 'duplicate entry',
                    at: '2026-11-01T00:05:00Z'
                },
                data: null
            }
        },
        {
            name: 'unicode-nfc',
            preimage: {
                v: 1,
                ledger: 'demo',
                seq: 2,
                block_height: 2,
                table: 'invoices',
                document_id: '01920000-0000-7000-8000-000000000001',
                version: 0,
                op: 'put',
                meta: {
                    actor: 'clerk-2',
                    reason: null,
                    at: '2026-11-01T00:10:00Z'
                },
                data: {
                    note: 'PLACEHOLDER'
                }
            }
        },
        {
            name: 'money-paisa',
            preimage: {
                v: 1,
                ledger: 'demo',
                seq: 3,
                block_height: 3,
                table: 'invoices',
                document_id: '01920000-0000-7000-8000-000000000001',
                version: 0,
                op: 'put',
                meta: {
                    actor: 'clerk-1',
                    reason: null,
                    at: '2026-11-01T00:15:00Z'
                },
                data: {
                    total_paisa: '50000000000',
                    cgst_bp: 900,
                    sgst_bp: 900
                }
            }
        }
    ],
    reject_tests: [
        {
            name: 'float',
            preimage: {
                v: 1,
                ledger: 'demo',
                seq: 0,
                block_height: 0,
                table: 'invoices',
                document_id: '01920000-0000-7000-8000-000000000001',
                version: 0,
                op: 'put',
                meta: {
                    actor: 'clerk-1',
                    reason: null,
                    at: '2026-11-01T00:00:00Z'
                },
                data: {
                    rate: 18.5
                }
            },
            expected_error: 'FloatNotAllowed'
        },
        {
            name: 'integer-out-of-range',
            preimage: {
                v: 1,
                ledger: 'demo',
                seq: 0,
                block_height: 0,
                table: 'invoices',
                document_id: '01920000-0000-7000-8000-000000000001',
                version: 0,
                op: 'put',
                meta: {
                    actor: 'clerk-1',
                    reason: null,
                    at: '2026-11-01T00:00:00Z'
                },
                data: {
                    n: 9007199254740992
                }
            },
            expected_error: 'IntegerOutOfRange'
        }
    ]
};

// Process unicode-nfc case: replace placeholder with actual combining char
testCases.leaf_tests[2].preimage.data.note = 'cafe' + String.fromCharCode(0x0301);

// Entries added by the hardening work go at the end of each list (H10.1)
testCases.leaf_tests.push(...extraLeafTests());
testCases.reject_tests.push(...extraRejectTests());

// Generate vectors
const vectors = {
    leaf_tests: [],
    node_test: null,
    empty_root: emptyRoot(),
    reject_tests: []
};

// Generate leaf tests
for (const test of testCases.leaf_tests) {
    const canonical = canonicalJSON(test.preimage);
    const hash = leafHash(canonical);
    vectors.leaf_tests.push({
        name: test.name,
        ...(test.group ? { group: test.group } : {}),
        preimage: test.preimage,
        canonical: canonical,
        expected_hash: hash
    });
}

// Generate node test (single-put left, delete right)
const leftHash = vectors.leaf_tests[0].expected_hash;
const rightHash = vectors.leaf_tests[1].expected_hash;
vectors.node_test = {
    left_hash: leftHash,
    right_hash: rightHash,
    expected_hash: nodeHash(leftHash, rightHash)
};

// Reject tests
for (const test of testCases.reject_tests) {
    vectors.reject_tests.push({
        name: test.name,
        preimage: test.preimage,
        expected_error: test.expected_error,
        ...(test.only ? { only: test.only } : {})
    });
}

// Put the merkle section first so a diff shows only added lines (decision D3)
const output = { merkle: merkleVectors(), ...vectors };

// Write through a temporary file and a rename, so a failed write leaves the old file (MRK-7.17)
function writeAtomically(file, text) {
    const tmp = file + '.tmp';
    try {
        fs.writeFileSync(tmp, text);
        fs.renameSync(tmp, file); // atomic on the same filesystem
    } catch (err) {
        try { fs.unlinkSync(tmp); } catch {}
        console.error(`error: could not write ${file}: ${err.message}`);
        process.exit(1);
    }
}

writeAtomically('skeleton/vectors/vectors.json', JSON.stringify(output, null, 2));

console.log('Generated vectors.json');
console.log('Hash prefixes:');
console.log('  single-put:', vectors.leaf_tests[0].expected_hash.substring(0, 8));
console.log('  delete:', vectors.leaf_tests[1].expected_hash.substring(0, 8));
console.log('  unicode-nfc:', vectors.leaf_tests[2].expected_hash.substring(0, 8));
console.log('  money-paisa:', vectors.leaf_tests[3].expected_hash.substring(0, 8));
console.log('  node:', vectors.node_test.expected_hash.substring(0, 8));
console.log('  empty-root:', vectors.empty_root.substring(0, 8));
