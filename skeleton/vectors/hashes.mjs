// Canonical JSON and RFC 6962 hashes used by the vector generator
import crypto from 'crypto';

// RFC 8785 canonical JSON implementation
export function canonicalJSON(obj) {
    if (obj === null) return 'null';
    if (typeof obj === 'boolean') return obj ? 'true' : 'false';
    if (typeof obj === 'number') {
        if (!Number.isFinite(obj)) throw new Error('Infinity and NaN not allowed');
        if (!Number.isInteger(obj)) throw new Error('Float not allowed');
        if (Math.abs(obj) >= 9007199254740992) throw new Error('Integer out of range');
        return String(obj);
    }
    if (typeof obj === 'string') {
        // NFC normalize
        const normalized = obj.normalize('NFC');
        // Escape
        let escaped = '';
        for (let i = 0; i < normalized.length; i++) {
            const ch = normalized[i];
            const code = normalized.charCodeAt(i);
            if (ch === '"') escaped += '\\"';
            else if (ch === '\\') escaped += '\\\\';
            else if (ch === '\b') escaped += '\\b';
            else if (ch === '\f') escaped += '\\f';
            else if (ch === '\n') escaped += '\\n';
            else if (ch === '\r') escaped += '\\r';
            else if (ch === '\t') escaped += '\\t';
            else if (code < 0x20) {
                escaped += '\\u' + code.toString(16).padStart(4, '0');
            } else {
                escaped += ch;
            }
        }
        return '"' + escaped + '"';
    }
    if (Array.isArray(obj)) {
        return '[' + obj.map(canonicalJSON).join(',') + ']';
    }
    if (typeof obj === 'object') {
        // Normalize all keys and check for duplicates
        const normalizedKeys = {};
        for (const key in obj) {
            const normalized = key.normalize('NFC');
            if (normalized in normalizedKeys) {
                throw new Error('Duplicate key after normalization');
            }
            normalizedKeys[normalized] = obj[key];
        }
        // Sort by UTF-16 code units (JavaScript's native string comparison)
        const keys = Object.keys(normalizedKeys).sort();
        const pairs = keys.map(key => canonicalJSON(key) + ':' + canonicalJSON(normalizedKeys[key]));
        return '{' + pairs.join(',') + '}';
    }
    throw new Error('Unsupported type');
}

export function leafHash(preimageBytes) {
    const prefixed = Buffer.concat([Buffer.from([0x00]), Buffer.from(preimageBytes, 'utf8')]);
    return crypto.createHash('sha256').update(prefixed).digest('hex');
}

export function nodeHash(leftHex, rightHex) {
    const left = Buffer.from(leftHex, 'hex');
    const right = Buffer.from(rightHex, 'hex');
    const prefixed = Buffer.concat([Buffer.from([0x01]), left, right]);
    return crypto.createHash('sha256').update(prefixed).digest('hex');
}

export function emptyRoot() {
    return crypto.createHash('sha256').update(Buffer.from('')).digest('hex');
}
