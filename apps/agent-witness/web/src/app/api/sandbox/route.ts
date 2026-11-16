import { ApiError } from "@kyrbeis/console-kit";
import { readConfig } from "../../../lib/config.js";
import { createSandbox, createStatus } from "../../../lib/sandbox/create.js";

export const dynamic = "force-dynamic";

/** POST /api/sandbox: creates a sandbox and returns only `{ id }` or a short error. */
export async function POST(): Promise<Response> {
  const config = readConfig(process.env);
  try {
    return Response.json(await createSandbox(config.apiUrl, fetch));
  } catch (e) {
    const message = e instanceof ApiError ? e.message : "Could not reach the ledger.";
    return Response.json({ error: message }, { status: createStatus(e) });
  }
}
