import { badRequest, createApiClient, routeError, toResponse } from "@kyrbeis/console-kit";
import { readConfig } from "../../../../lib/config.js";
import { parseId } from "../../../../lib/routes.js";
import { loadSandbox } from "../../../../lib/sandbox/load.js";

export const dynamic = "force-dynamic";

/** GET /api/sandbox/[id]: a query; verify report, rows, and the finding row's proof. */
export async function GET(
  _request: Request,
  context: { params: Promise<{ id: string }> },
): Promise<Response> {
  const id = parseId((await context.params).id);
  const reply = async () => {
    if (id === null) return badRequest("Bad query.");
    const config = readConfig(process.env);
    try {
      return { status: 200, body: await loadSandbox(createApiClient(config.apiUrl, fetch), id) };
    } catch (e) {
      return routeError(e);
    }
  };
  return toResponse(await reply());
}
