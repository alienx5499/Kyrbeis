import { createApiClient } from "@kyrbeis/console-kit";
import { bundleText } from "../../../../lib/bundle.js";
import { loadBundle } from "../../../../lib/bundleLoad.js";
import { readConfig } from "../../../../lib/config.js";
import { errorResponse } from "../../../../lib/http.js";

export const dynamic = "force-dynamic";

/** GET /api/bundle/[id]: 3 + N upstream GETs, answered as a downloadable proof bundle. */
export async function GET(
  _request: Request,
  ctx: { params: Promise<{ id: string }> },
): Promise<Response> {
  const { id } = await ctx.params;
  const { apiUrl, ledgerId } = readConfig(process.env);
  try {
    const bundle = await loadBundle(createApiClient(apiUrl, fetch), ledgerId, id);
    const name = id.replace(/[^A-Za-z0-9-]/g, "_");
    return new Response(bundleText(bundle), {
      status: 200,
      headers: {
        "Content-Type": "application/json",
        "Content-Disposition": `attachment; filename="invoice-${name}-bundle.json"`,
      },
    });
  } catch (e) {
    return errorResponse(e);
  }
}
