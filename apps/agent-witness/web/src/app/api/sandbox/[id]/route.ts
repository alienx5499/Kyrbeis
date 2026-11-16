import { ApiError } from "@kyrbeis/console-kit";
import { createClient } from "../../../../lib/client.js";
import { readConfig } from "../../../../lib/config.js";
import { parseSandboxId } from "../../../../lib/sandbox/id.js";
import { loadSandbox } from "../../../../lib/sandbox/load.js";

export const dynamic = "force-dynamic";

/** GET /api/sandbox/[id]: a query; verify report, rows, and the finding row's proof. */
export async function GET(
  _request: Request,
  context: { params: Promise<{ id: string }> },
): Promise<Response> {
  const id = parseSandboxId((await context.params).id);
  if (id === null) return Response.json({ error: "Bad query." }, { status: 400 });
  const config = readConfig(process.env);
  try {
    return Response.json(await loadSandbox(createClient(config.apiUrl, fetch), id));
  } catch (e) {
    const message = e instanceof ApiError ? e.message : "Could not reach the ledger.";
    return Response.json({ error: message }, { status: 502 });
  }
}
