import { ApiError, FIXED_ERROR } from "@kyrbeis/console-kit";
import type { SandboxView } from "./load.js";

/** Reads `{ error }` from one of the app's own routes; any failure becomes the fixed error. */
async function readJson(res: Response): Promise<Record<string, unknown>> {
  try {
    return (await res.json()) as Record<string, unknown>;
  } catch {
    throw FIXED_ERROR;
  }
}

const CODES: Record<number, string> = { 429: "sandbox_rate_limited", 503: "sandbox_disabled" };

/** Browser call: POST /api/sandbox. Returns only the id; a refusal throws a short ApiError. */
export async function postSandbox(fetchImpl: typeof fetch = fetch): Promise<{ id: string }> {
  let res: Response;
  try {
    res = await fetchImpl("/api/sandbox", { method: "POST" });
  } catch {
    throw FIXED_ERROR;
  }
  const body = await readJson(res);
  if (!res.ok) {
    const message = typeof body["error"] === "string" ? body["error"] : FIXED_ERROR.message;
    throw new ApiError(CODES[res.status] ?? "network", message);
  }
  if (typeof body["id"] !== "string") throw FIXED_ERROR;
  return { id: body["id"] };
}

/** Browser call: GET /api/sandbox/{id}, a query. */
export async function getSandbox(
  id: string,
  fetchImpl: typeof fetch = fetch,
): Promise<SandboxView> {
  let res: Response;
  try {
    res = await fetchImpl(`/api/sandbox/${encodeURIComponent(id)}`);
  } catch {
    throw FIXED_ERROR;
  }
  const body = await readJson(res);
  if (!res.ok) {
    throw new ApiError(
      "network",
      typeof body["error"] === "string" ? body["error"] : FIXED_ERROR.message,
    );
  }
  return body as unknown as SandboxView;
}
