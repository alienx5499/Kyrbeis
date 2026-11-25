import { createApiClient } from "@kyrbeis/console-kit";
import { readConfig } from "../../../lib/config.js";
import { badRequest, errorResponse } from "../../../lib/http.js";

export const dynamic = "force-dynamic";

/** GET /api/proof?seq&digest: one upstream inclusion proof request. */
export async function GET(request: Request): Promise<Response> {
  const params = new URL(request.url).searchParams;
  const rawSeq = params.get("seq") ?? "";
  const digest = params.get("digest") ?? "";
  const seq = /^\d{1,15}$/.test(rawSeq) ? parseInt(rawSeq, 10) : -1;
  if (seq < 0) return badRequest("seq must be a whole number");
  if (digest === "") return badRequest("digest is required");
  const config = readConfig(process.env);
  try {
    const proof = await createApiClient(config.apiUrl, fetch).inclusionProof(
      config.ledgerId,
      seq,
      digest,
    );
    return Response.json(proof);
  } catch (e) {
    return errorResponse(e);
  }
}
