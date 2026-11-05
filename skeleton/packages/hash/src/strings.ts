import { HashError } from "./errors.js";

/** Throw `InvalidString` when `s` holds an unpaired surrogate (HTS-3.6). */
export function assertWellFormed(s: string): void {
  for (let i = 0; i < s.length; i++) {
    const unit = s.charCodeAt(i);
    if (unit >= 0xd800 && unit <= 0xdbff) {
      const next = i + 1 < s.length ? s.charCodeAt(i + 1) : 0;
      if (next < 0xdc00 || next > 0xdfff) {
        throw new HashError("InvalidString", "unpaired high surrogate");
      }
      i++;
    } else if (unit >= 0xdc00 && unit <= 0xdfff) {
      throw new HashError("InvalidString", "unpaired low surrogate");
    }
  }
}

/** The NFC form of a well-formed string (HTS-3.3). Throws `InvalidString` first. */
export function normalized(s: string): string {
  assertWellFormed(s);
  return s.normalize("NFC");
}

/** The JSON text of one string: well-formed, NFC, then `JSON.stringify` (HTS-3.5). */
export function text(s: string): string {
  return JSON.stringify(normalized(s));
}
