import { routeError, toResponse } from "@kyrbeis/console-kit";
import { readConfig } from "../../../lib/config.js";
import { createSandbox, createStatus, visitorIp } from "../../../lib/sandbox/create.js";

export const dynamic = "force-dynamic";

/** POST /api/sandbox: creates a sandbox and returns only `{ id }` or `{ error, message }`. */
export async function POST(request: Request): Promise<Response> {
  const config = readConfig(process.env);
  // Server-only secret: never NEXT_PUBLIC_, never in a response.
  const forward = { ip: visitorIp(request.headers), key: process.env.SANDBOX_PROXY_KEY };
  try {
    return toResponse({ status: 200, body: await createSandbox(config.apiUrl, fetch, forward) });
  } catch (e) {
    return toResponse({ status: createStatus(e), body: routeError(e).body });
  }
}
