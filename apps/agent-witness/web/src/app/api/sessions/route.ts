import { createClient } from "../../../lib/client.js";
import { readConfig } from "../../../lib/config.js";
import { handleSessions } from "../../../lib/routes.js";

export const dynamic = "force-dynamic";

export async function GET(request: Request): Promise<Response> {
  const config = readConfig(process.env);
  const client = createClient(config.apiUrl, fetch);
  const { status, body } = await handleSessions(
    client,
    config.ledgerId,
    new URL(request.url).searchParams,
  );
  return Response.json(body, { status });
}
