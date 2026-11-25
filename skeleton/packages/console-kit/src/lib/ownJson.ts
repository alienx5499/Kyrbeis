import { FIXED_ERROR } from "../api.js";

/** Calls one of the app's own routes; a network failure or a non-JSON body throws the fixed error. */
export async function fetchOwnJson(
  url: string,
  fetchImpl: typeof fetch = globalThis.fetch,
  init?: RequestInit,
): Promise<{ ok: boolean; body: unknown }> {
  try {
    const res = await fetchImpl(url, init);
    return { ok: res.ok, body: JSON.parse(await res.text()) };
  } catch {
    throw FIXED_ERROR;
  }
}
