import { ApiError } from "../api.js";
import { isRecord } from "./isRecord.js";

export { isRecord };

/** The one error for upstream data whose shape this code cannot read. */
export const MALFORMED = new ApiError(
  "malformed",
  "The ledger sent something this page can't read. Reload to try again.",
);

/** `data` as a plain object; anything else throws MALFORMED. `what` names it for readers of the code. */
export function record(data: unknown, _what: string): Record<string, unknown> {
  if (!isRecord(data)) throw MALFORMED;
  return data;
}

/** The string member `key` of `r`; anything else throws MALFORMED. */
export function str(r: Record<string, unknown>, key: string, _what: string): string {
  const v = r[key];
  if (typeof v !== "string") throw MALFORMED;
  return v;
}
