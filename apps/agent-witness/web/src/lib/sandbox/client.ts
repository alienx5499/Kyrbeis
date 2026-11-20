import { ApiError, FIXED_ERROR, isRecord } from "@kyrbeis/console-kit";
import { withBase } from "../basePath.js";
import { MESSAGES } from "./create.js";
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
  if (!isRecord(body)) throw FIXED_ERROR;
  return body;
}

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
    // The route's code picks a handwritten line; the server's own text is never shown.
    const code =
      typeof body.error === "string" && Object.hasOwn(MESSAGES, body.error)
        ? body.error
        : "network";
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
