import { HashError } from "./errors.js";
import { writeJson } from "./json.js";
import { integerText } from "./numbers.js";
import { text } from "./strings.js";
import type { PreimageInput } from "./types.js";

const DOCUMENT_ID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;
/** Rust's `v` is a `u32`; the other header integers are `u64`, capped here at 2^53 - 1. */
const MAX_V = 2 ** 32 - 1;
const MAX_HEADER = Number.MAX_SAFE_INTEGER;

/** Decimal text of a header integer: the integer checks, then Rust's unsigned range. */
function headerText(n: number, max: number): string {
  const out = integerText(n);
  if (n < 0 || n > max) {
    throw new HashError("IntegerOutOfRange", "header integers are unsigned, as in Rust");
  }
  return out;
}

/**
 * Canonical JSON bytes of one revision's preimage (RFC 8785, NFC strings,
 * UTF-16 key order). Throws `HashError` on the first failed check, in the
 * order of HTS-3.7.
 */
export function canonicalPreimage(input: PreimageInput): Uint8Array {
  // 1. document_id
  if (typeof input.document_id !== "string" || !DOCUMENT_ID.test(input.document_id)) {
    throw new HashError("InvalidDocumentId", "document_id must be a lowercase UUID");
  }

  // 2. op with data
  if (input.op !== "put" && input.op !== "delete") {
    throw new TypeError('op must be "put" or "delete"');
  }
  if (input.op === "delete" && input.data !== null) {
    throw new HashError("DataOnDelete", "a delete carries no data");
  }
  if (input.op === "put" && input.data === null) {
    throw new HashError("MissingDataOnPut", "a put needs data");
  }

  // 3. integers, in this order
  const v = headerText(input.v, MAX_V);
  const seq = headerText(input.seq, MAX_HEADER);
  const blockHeight = headerText(input.block_height, MAX_HEADER);
  const version = headerText(input.version, MAX_HEADER);

  // 4. data, depth first in sorted key order
  const data = input.data === null ? "null" : writeJson(input.data);

  // 5. the other strings
  const ledger = text(input.ledger);
  const actor = text(input.meta.actor);
  const at = text(input.meta.at);
  const reason = input.meta.reason === null ? "null" : text(input.meta.reason);
  const table = text(input.table);
  const op = text(input.op);
  const documentId = text(input.document_id);

  // 6. assemble in the fixed order, which is the UTF-16 order of the key names
  const out =
    `{"block_height":${blockHeight},"data":${data},"document_id":${documentId},` +
    `"ledger":${ledger},"meta":{"actor":${actor},"at":${at},"reason":${reason}},` +
    `"op":${op},"seq":${seq},"table":${table},"v":${v},"version":${version}}`;
  return new TextEncoder().encode(out);
}
