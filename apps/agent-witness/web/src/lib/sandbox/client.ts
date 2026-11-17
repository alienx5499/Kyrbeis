import { ApiError, FIXED_ERROR } from "@kyrbeis/console-kit";
import { withBase } from "../basePath.js";
import type { SandboxView } from "./load.js";
import { isSandboxView } from "./shape.js";

/** Reads the JSON of one of the app's own routes; any failure becomes the fixed error. */
async function readJson(res: Response): Promise<Record<string, unknown>> {
  let body: unknown;
  try {
    body = await res.json();
  } catch {
    throw FIXED_ERROR;
  }
  if (typeof body !== "object" || body === null || Array.isArray(body)) throw FIXED_ERROR;
  return body as Record<string, unknown>;
}

/** Handwritten lines; the server's own text is never shown. */
const MESSAGES: Record<string, string> = {
  sandbox_rate_limited: "Too many tries. Wait a little, then try again.",
  sandbox_disabled: "The sandbox is switched off right now.",
};

const CODES: Record<number, string> = { 429: "sandbox_rate_limited", 503: "sandbox_disabled" };

/** Browser call: POST /api/sandbox. Returns only the id; a refusal throws a short ApiError. */
export async function postSandbox(fetchImpl: typeof fetch = fetch): Promise<{ id: string }> {
  let res: Response;
  try {
    res = await fetchImpl(withBase("/api/sandbox"), { method: "POST" });
  } catch {
    throw FIXED_ERROR;
  }
  const body = await readJson(res);
  if (!res.ok) {
    const code = CODES[res.status] ?? "network";
    throw new ApiError(code, MESSAGES[code] ?? FIXED_ERROR.message);
  }
  if (typeof body.id !== "string") throw FIXED_ERROR;
  return { id: body.id };
}

/** Browser call: GET /api/sandbox/{id}, a query. */
export async function getSandbox(
  id: string,
  fetchImpl: typeof fetch = fetch,
): Promise<SandboxView> {
  let res: Response;
  try {
    res = await fetchImpl(withBase(`/api/sandbox/${encodeURIComponent(id)}`));
  } catch {
    throw FIXED_ERROR;
  }
  const body = await readJson(res);
  if (!res.ok) {
    throw FIXED_ERROR;
  }
  if (!isSandboxView(body)) throw FIXED_ERROR;
  return body;
}
