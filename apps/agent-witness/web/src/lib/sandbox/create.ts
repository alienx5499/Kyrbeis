import { ApiError } from "@kyrbeis/console-kit";

/** Short handwritten lines for the two refusals the sandbox route can give. */
const MESSAGES: Record<string, string> = {
  sandbox_rate_limited: "Too many tries. Wait a little, then try again.",
  sandbox_disabled: "The sandbox is switched off right now.",
};
const FAILED = "Could not reach the ledger.";

/**
 * The one POST in this app, and it carries no credentials: `POST /sandbox` needs no token.
 * Returns only the new ledger id; a refusal throws an ApiError with a short message.
 */
export async function createSandbox(
  baseUrl: string,
  fetchImpl: typeof fetch,
): Promise<{ id: string }> {
  let res: Response;
  let body: unknown;
  try {
    res = await fetchImpl(`${baseUrl}/sandbox`, { method: "POST" });
    body = JSON.parse(await res.text());
  } catch {
    throw new ApiError("network", FAILED);
  }
  const rec = (body ?? {}) as Record<string, unknown>;
  if (!res.ok) {
    const code = typeof rec["error"] === "string" ? rec["error"] : "error";
    throw new ApiError(code, MESSAGES[code] ?? FAILED);
  }
  const id = rec["sandbox_ledger_id"];
  if (typeof id !== "string") throw new ApiError("network", FAILED);
  return { id };
}

/** Status for a create failure, for the route handler. */
export function createStatus(e: unknown): number {
  if (e instanceof ApiError) {
    if (e.code === "sandbox_rate_limited") return 429;
    if (e.code === "sandbox_disabled") return 503;
  }
  return 502;
}
