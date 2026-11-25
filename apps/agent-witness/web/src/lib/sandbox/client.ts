import { ApiError, FIXED_ERROR, fetchOwnJson, isRecord } from "@kyrbeis/console-kit";
import { withBase } from "../basePath.js";
import { MESSAGES } from "./create.js";
import type { SandboxView } from "./load.js";
import { isSandboxView } from "./shape.js";

/** Reads one of the app's own routes; any failure or a non-object body becomes the fixed error. */
async function readJson(
  url: string,
  fetchImpl: typeof fetch,
  init?: RequestInit,
): Promise<{ ok: boolean; body: Record<string, unknown> }> {
  const { ok, body } = await fetchOwnJson(url, fetchImpl, init);
  if (!isRecord(body)) throw FIXED_ERROR;
  return { ok, body };
}

/** Browser call: POST /api/sandbox. Returns only the id; a refusal throws a short ApiError. */
export async function postSandbox(fetchImpl: typeof fetch = fetch): Promise<{ id: string }> {
  const { ok, body } = await readJson(withBase("/api/sandbox"), fetchImpl, { method: "POST" });
  if (!ok) {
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
  const { ok, body } = await readJson(
    withBase(`/api/sandbox/${encodeURIComponent(id)}`),
    fetchImpl,
  );
  if (!ok) throw FIXED_ERROR;
  if (!isSandboxView(body)) throw FIXED_ERROR;
  return body;
}
