// Small builders shared by the canonical writer tests. They build inputs and
// read results; none of them re-implements canonical writing.
import {
  HashError,
  canonicalPreimage,
  type Json,
  type Meta,
  type PreimageInput,
} from "../../src/index.js";

export const DOC_ID = "01920000-0000-7000-8000-000000000001";

/** A valid put with empty-object data; override any field. */
export function basePreimage(over: Partial<PreimageInput> = {}): PreimageInput {
  return {
    v: 1,
    ledger: "demo",
    seq: 0,
    block_height: 0,
    table: "invoices",
    document_id: DOC_ID,
    version: 0,
    op: "put",
    meta: { actor: "clerk-1", reason: null, at: "2026-11-01T00:00:00Z" },
    data: {},
    ...over,
  };
}

/** A valid put carrying the given data. */
export function withData(data: Json | null): PreimageInput {
  return basePreimage({ data });
}

/** A valid put with one top-level field replaced, whatever its type. */
export function withField(name: string, value: unknown): PreimageInput {
  return { ...basePreimage(), [name]: value } as PreimageInput;
}

/** A valid put with several top-level fields replaced, whatever their types. */
export function withFields(over: Record<string, unknown>): PreimageInput {
  return { ...basePreimage(), ...over } as PreimageInput;
}

/** A valid put with one `meta` field replaced, whatever its type. */
export function withMetaField(name: string, value: unknown): PreimageInput {
  const meta = { actor: "clerk-1", reason: null, at: "2026-11-01T00:00:00Z", [name]: value };
  return basePreimage({ meta: meta as Meta });
}

/** Treat any value as `Json`, for inputs that break the type on purpose. */
export function asJson(value: unknown): Json {
  return value as Json;
}

/** What `fn` threw, or `undefined` when it returned. */
export function caught(fn: () => unknown): unknown {
  try {
    fn();
  } catch (error) {
    return error;
  }
  return undefined;
}

/** The `HashError` code `canonicalPreimage(input)` throws; fails if it throws anything else. */
export function codeOf(input: PreimageInput): string {
  const error = caught(() => canonicalPreimage(input));
  if (!(error instanceof HashError)) {
    throw new Error(`expected a HashError, got ${String(error)}`);
  }
  return error.code;
}

/** The canonical output decoded as UTF-8 text. */
export function textOf(input: PreimageInput): string {
  return new TextDecoder().decode(canonicalPreimage(input));
}
