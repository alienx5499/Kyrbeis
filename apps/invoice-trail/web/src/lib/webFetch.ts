import { ApiError, FIXED_ERROR, type InclusionJson } from "@kyrbeis/console-kit";
import { withBase } from "./basePath.js";

/** The app route that downloads one invoice's proof bundle. */
export function bundleUrl(id: string): string {
  return withBase(`/api/bundle/${encodeURIComponent(id)}`);
}

/** Browser fetch of one inclusion proof through the app route. */
export async function fetchProof(seq: number, digestId: string): Promise<InclusionJson> {
  const url = withBase(
    `/api/proof?seq=${encodeURIComponent(String(seq))}&digest=${encodeURIComponent(digestId)}`,
  );
  let res: Response;
  let body: unknown;
  try {
    res = await fetch(url, { method: "GET" });
    body = JSON.parse(await res.text());
  } catch {
    throw FIXED_ERROR;
  }
  if (!res.ok) {
    const b = (body ?? {}) as Record<string, unknown>;
    if (typeof b.error === "string" && typeof b.message === "string") {
      throw new ApiError(b.error, b.message);
    }
    throw FIXED_ERROR;
  }
  return body as InclusionJson;
}
