import { ApiError, FIXED_ERROR } from "@kyrbeis/console-kit";

/** Short handwritten lines for the two refusals the sandbox route can give. */
export const MESSAGES: Record<string, string> = {
  sandbox_rate_limited: "You've made a lot of sandboxes this hour. Try again a little later.",
  sandbox_disabled: "The sandbox is closed for now. The rest of the site still works.",
};

/** The visitor address and the proxy key the API trusts it with; both are needed to forward. */
export interface Forward {
  ip?: string;
  key?: string;
}

/**
 * The visitor address Vercel sets on the incoming request: the first `x-forwarded-for` entry, else
 * `x-real-ip`. Vercel overwrites both, so a browser cannot choose them.
 */
export function visitorIp(headers: Headers): string | undefined {
  const ip =
    headers.get("x-forwarded-for")?.split(",")[0]?.trim() || headers.get("x-real-ip")?.trim();
  return ip || undefined;
}

/**
 * The one POST in this app. `POST /sandbox` needs no token; with an address and the proxy key it
 * names the visitor so each one has their own rate limit.
 * Returns only the new ledger id; a refusal throws an ApiError with a short message.
 */
export async function createSandbox(
  baseUrl: string,
  fetchImpl: typeof fetch,
  forward?: Forward,
): Promise<{ id: string }> {
  const headers: Record<string, string> =
    forward?.ip && forward.key
      ? { "x-kyrbeis-client-ip": forward.ip, "x-kyrbeis-proxy-key": forward.key }
      : {};
  let res: Response;
  let body: unknown;
  try {
    res = await fetchImpl(`${baseUrl}/sandbox`, { method: "POST", headers });
    body = JSON.parse(await res.text());
  } catch {
    throw new ApiError("network", FIXED_ERROR.message);
  }
  const rec = (body ?? {}) as Record<string, unknown>;
  if (!res.ok) {
    const code = typeof rec.error === "string" ? rec.error : "error";
    throw new ApiError(code, MESSAGES[code] ?? FIXED_ERROR.message);
  }
  const id = rec.sandbox_ledger_id;
  if (typeof id !== "string") throw new ApiError("network", FIXED_ERROR.message);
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
