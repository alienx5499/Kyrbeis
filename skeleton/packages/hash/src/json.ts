import { HashError } from "./errors.js";
import { integerText } from "./numbers.js";
import { normalized, text } from "./strings.js";
import type { Json } from "./types.js";

/** Canonical JSON text of a data value (HTS-3.1 to 3.7, HTS-4). */
export function writeJson(value: Json): string {
  if (value === null) return "null";
  switch (typeof value) {
    case "boolean":
      return value ? "true" : "false";
    case "number":
      return integerText(value);
    case "string":
      return text(value);
    case "object":
      return Array.isArray(value) ? writeArray(value) : writeObject(value);
    default:
      throw new TypeError(`value of type ${typeof value} is not JSON`);
  }
}

function writeArray(items: Json[]): string {
  const parts: string[] = [];
  for (const item of items) {
    parts.push(writeJson(item));
  }
  return `[${parts.join(",")}]`;
}

function writeObject(object: { [key: string]: Json }): string {
  // Scan and normalise every key first, so a bad key is reported before any
  // value is visited.
  const byName = new Map<string, string>();
  const names: string[] = [];
  for (const original of Object.keys(object)) {
    const name = normalized(original);
    names.push(name);
    byName.set(name, original);
  }
  // Default sort compares UTF-16 code units (HTS-3.2).
  names.sort();
  for (let i = 1; i < names.length; i++) {
    if (names[i] === names[i - 1]) {
      throw new HashError("DuplicateKeyAfterNormalization", "keys collide after NFC");
    }
  }
  const parts: string[] = [];
  for (const name of names) {
    const original = byName.get(name) as string;
    parts.push(`${JSON.stringify(name)}:${writeJson(object[original] as Json)}`);
  }
  return `{${parts.join(",")}}`;
}
