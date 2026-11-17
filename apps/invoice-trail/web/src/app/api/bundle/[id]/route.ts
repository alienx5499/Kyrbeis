import { type AnchorJson, ApiError, type InclusionJson } from "@kyrbeis/console-kit";
import { assembleBundle } from "../../../../lib/bundle.js";
import { createClient } from "../../../../lib/client.js";
import { readConfig } from "../../../../lib/config.js";
import { mapLimit, smallestCovering } from "../../../../lib/covering.js";
import { errorResponse } from "../../../../lib/http.js";

export const dynamic = "force-dynamic";

const IN_FLIGHT = 4;

async function anchorOrNull(p: Promise<AnchorJson>): Promise<AnchorJson | null> {
  try {
    return await p;
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_anchor") return null;
    throw e;
  }
}

/** GET /api/bundle/[id]: 3 + N upstream GETs, answered as a downloadable proof bundle. */
export async function GET(
  _request: Request,
  ctx: { params: Promise<{ id: string }> },
): Promise<Response> {
  const { id } = await ctx.params;
  const { apiUrl, ledgerId } = readConfig(process.env);
  const client = createClient(apiUrl, fetch);
  try {
    const history = await client.history(ledgerId, "invoices", id);
    const digests = await client.digests(ledgerId);
    const newest = history[history.length - 1];
    const digest = newest === undefined ? null : smallestCovering(digests, newest);
    let inclusions: Array<InclusionJson | null> = history.map(() => null);
    let anchor: AnchorJson | null = null;
    if (digest !== null) {
      const [proofs, found] = await Promise.all([
        mapLimit(history, IN_FLIGHT, (r) => client.inclusionProof(ledgerId, r.seq, digest.id)),
        anchorOrNull(client.anchor(ledgerId, digest.id)),
      ]);
      inclusions = proofs;
      anchor = found;
    }
    const bundle = assembleBundle({
      ledgerId,
      documentId: id,
      history,
      inclusions,
      digest,
      anchor,
    });
    const name = id.replace(/[^A-Za-z0-9-]/g, "_");
    return new Response(JSON.stringify(bundle), {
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
