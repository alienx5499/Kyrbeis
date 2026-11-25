import { routeError, toResponse } from "@kyrbeis/console-kit";
import { readConfig } from "../../../lib/config.js";
import { createSandbox, createStatus } from "../../../lib/sandbox/create.js";

export const dynamic = "force-dynamic";

/** POST /api/sandbox: creates a sandbox and returns only `{ id }` or `{ error, message }`. */
export async function POST(): Promise<Response> {
  const config = readConfig(process.env);
  try {
    return toResponse({ status: 200, body: await createSandbox(config.apiUrl, fetch) });
  } catch (e) {
    return toResponse({ status: createStatus(e), body: routeError(e).body });
  }
}
