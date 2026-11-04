// Merkle vectors for skeleton/vectors/vectors.json (section "merkle").
// Independent of the Rust code: only the built-in crypto module is used.
import crypto from 'crypto';

// Expected 8-character prefixes, copied from the requirements (MRK-7.7 to MRK-7.12).
// They are never derived from output. If a value disagrees, the generator is wrong.
const EXPECTED = {
    leaf0: '305df59f',
    roots: { 2: '60a53eed', 4: 'bdd1c5ff', 7: '0b007fb9' },
    inclusion: {
        '3,7': ['fca89f57', '60a53eed', '8eae6bd3'],
        '6,7': ['985bb5d3', 'bdd1c5ff']
    },
    consistency: {
        '4,7': ['8eae6bd3'],
        '3,7': ['fca89f57', 'f7683632', '60a53eed', '8eae6bd3']
    }
};

function differs(actual, expected) {
    return typeof actual !== 'string' || actual.slice(0, 8) !== expected;
}

// Throws an error naming the first value whose first 8 hex characters differ
// from the table. A missing value counts as different.
function checkPrefixes(section) {
    const { leaves, roots, inclusion_proofs, consistency_proofs } = section;
    const counts = [[leaves, 7, 'leaves'], [roots, 7, 'roots'],
        [inclusion_proofs, 2, 'inclusion proofs'], [consistency_proofs, 2, 'consistency proofs']];
    for (const [list, want, name] of counts) {
        if (list.length !== want) {
            throw new Error(`prefix mismatch: ${list.length} ${name} (expected ${want})`);
        }
    }
    if (differs(leaves[0]?.leaf_hash, EXPECTED.leaf0)) {
        throw new Error(`prefix mismatch: leaf 0 (expected ${EXPECTED.leaf0})`);
    }
    for (const size of [2, 4, 7]) {
        const found = roots.find(r => r.tree_size === size);
        if (differs(found?.root, EXPECTED.roots[size])) {
            throw new Error(`prefix mismatch: root at ${size} (expected ${EXPECTED.roots[size]})`);
        }
    }
    for (const [key, prefixes] of Object.entries(EXPECTED.inclusion)) {
        const [index, size] = key.split(',').map(Number);
        const found = inclusion_proofs.find(p => p.leaf_index === index && p.tree_size === size);
        if (found?.path?.length !== prefixes.length) {
            throw new Error(`prefix mismatch: inclusion ${index} at ${size}, ${found?.path?.length} hashes (expected ${prefixes.length})`);
        }
        prefixes.forEach((expected, i) => {
            if (differs(found?.path?.[i], expected)) {
                throw new Error(`prefix mismatch: inclusion ${index} at ${size}, hash ${i} (expected ${expected})`);
            }
        });
    }
    for (const [key, prefixes] of Object.entries(EXPECTED.consistency)) {
        const [oldSize, newSize] = key.split(',').map(Number);
        const found = consistency_proofs.find(p => p.old_size === oldSize && p.new_size === newSize);
        if (found?.path?.length !== prefixes.length) {
            throw new Error(`prefix mismatch: consistency ${oldSize} to ${newSize}, ${found?.path?.length} hashes (expected ${prefixes.length})`);
        }
        prefixes.forEach((expected, i) => {
            if (differs(found?.path?.[i], expected)) {
                throw new Error(`prefix mismatch: consistency ${oldSize} to ${newSize}, hash ${i} (expected ${expected})`);
            }
        });
    }
}

// Independent RFC 6962 code. Hashes are Buffers until the output object is built.
const sha256 = (...parts) => crypto.createHash('sha256').update(Buffer.concat(parts)).digest();
const leafHash = (text) => sha256(Buffer.from([0x00]), Buffer.from(text, 'utf8'));
const nodeHash = (l, r) => sha256(Buffer.from([0x01]), l, r);
const EMPTY = sha256(); // SHA-256 of the empty string

// Largest power of two strictly less than n, for n >= 2. Found by doubling.
function splitPoint(n) {
    let k = 1;
    while (k * 2 < n) k *= 2;
    return k;
}

// MTH, RFC 6962 section 2.1.
function mth(leaves) {
    if (leaves.length === 0) return EMPTY;
    if (leaves.length === 1) return leaves[0];
    const k = splitPoint(leaves.length);
    return nodeHash(mth(leaves.slice(0, k)), mth(leaves.slice(k)));
}

// PATH, RFC 6962 section 2.1.1.
function path(m, leaves) {
    if (leaves.length <= 1) return [];
    const k = splitPoint(leaves.length);
    return m < k
        ? [...path(m, leaves.slice(0, k)), mth(leaves.slice(k))]
        : [...path(m - k, leaves.slice(k)), mth(leaves.slice(0, k))];
}

// SUBPROOF, RFC 6962 section 2.1.2. b is true only at the top call.
function subproof(m, leaves, b) {
    const n = leaves.length;
    if (m === n) return b ? [] : [mth(leaves)];
    const k = splitPoint(n);
    return m <= k
        ? [...subproof(m, leaves.slice(0, k), b), mth(leaves.slice(k))]
        : [...subproof(m - k, leaves.slice(k), false), mth(leaves.slice(0, k))];
}

const hex = (buf) => buf.toString('hex');

export function merkleVectors() {
    const inputs = [0, 1, 2, 3, 4, 5, 6].map(i => `leaf-${i}`);
    const leaves = inputs.map(leafHash);
    const root = (size) => mth(leaves.slice(0, size));

    const inclusion = (index, size) => ({
        leaf_index: index,
        tree_size: size,
        path: path(index, leaves.slice(0, size)).map(hex),
        root: hex(root(size))
    });
    const consistency = (oldSize, newSize) => ({
        old_size: oldSize,
        new_size: newSize,
        path: subproof(oldSize, leaves.slice(0, newSize), true).map(hex),
        old_root: hex(root(oldSize)),
        new_root: hex(root(newSize))
    });

    const section = {
        leaves: inputs.map((input, i) => ({ input, leaf_hash: hex(leaves[i]) })),
        roots: [1, 2, 3, 4, 5, 6, 7].map(size => ({ tree_size: size, root: hex(root(size)) })),
        inclusion_proofs: [inclusion(3, 7), inclusion(6, 7)],
        consistency_proofs: [consistency(4, 7), consistency(3, 7)]
    };
    checkPrefixes(section);
    return section;
}
