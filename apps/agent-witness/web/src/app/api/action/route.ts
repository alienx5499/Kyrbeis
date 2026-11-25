import { toResponse } from "@kyrbeis/console-kit";
import { createClient } from "../../../lib/client.js";
import { readConfig } from "../../../lib/config.js";
import { handleAction } from "../../../lib/routes.js";

export const dynamic = "force-dynamic";

export async function GET(request: Request): Promise<Response> {
  const config = readConfig(process.env);
  const client = createClient(config.apiUrl, fetch);
  return toResponse(await handleAction(client, config.ledgerId, new URL(request.url).searchParams));
}
