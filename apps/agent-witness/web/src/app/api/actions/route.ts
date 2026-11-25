import { createApiClient, toResponse } from "@kyrbeis/console-kit";
import { readConfig } from "../../../lib/config.js";
import { handleActions } from "../../../lib/routes.js";

export const dynamic = "force-dynamic";

export async function GET(request: Request): Promise<Response> {
  const config = readConfig(process.env);
  const client = createApiClient(config.apiUrl, fetch);
  return toResponse(
    await handleActions(client, config.ledgerId, new URL(request.url).searchParams),
  );
}
