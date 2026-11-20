import { FIXED_ERROR } from "@kyrbeis/console-kit";
import type { ActionPage } from "./actions.js";
import { withBase } from "./basePath.js";
import type { ActionDetail } from "./detail.js";
import type { OlderSessions } from "./sessions.js";

/** The app route that answers one action's detail as JSON; also the download link. */
export function actionJsonUrl(id: string): string {
  return withBase(`/api/action?id=${encodeURIComponent(id)}`);
}

/** GET one of the app's own route handlers; any failure becomes the fixed error. */
async function get<T>(url: string, fetchImpl: typeof fetch): Promise<T> {
  try {
    const res = await fetchImpl(url);
    if (!res.ok) throw FIXED_ERROR;
    return (await res.json()) as T;
  } catch {
    throw FIXED_ERROR;
  }
}

export function fetchActions(
  sessionId: string,
  offset: number,
  fetchImpl: typeof fetch = fetch,
): Promise<ActionPage> {
  return get(
    withBase(`/api/actions?session=${encodeURIComponent(sessionId)}&offset=${offset}`),
    fetchImpl,
  );
}

export function fetchSessions(
  offset: number,
  fetchImpl: typeof fetch = fetch,
): Promise<OlderSessions> {
  return get(withBase(`/api/sessions?offset=${offset}`), fetchImpl);
}

export function fetchAction(id: string, fetchImpl: typeof fetch = fetch): Promise<ActionDetail> {
  return get(actionJsonUrl(id), fetchImpl);
}
