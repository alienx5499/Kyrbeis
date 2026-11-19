import { ApiError } from "../api.js";
import type { AnchorJson } from "../api-types.js";

/** A digest with no anchor yet is normal: `unknown_anchor` becomes null, other errors pass on. */
export async function anchorOrNull(p: Promise<AnchorJson>): Promise<AnchorJson | null> {
  try {
    return await p;
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_anchor") return null;
    throw e;
  }
}
