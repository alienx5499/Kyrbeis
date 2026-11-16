import { ApiError, type ApiClient } from "@kyrbeis/console-kit";
import { loadActionPage } from "./actions.js";
import { loadAction } from "./detail.js";
import { loadOlderSessions, readSessionIndex } from "./sessions.js";
import { revisionData } from "./timeline.js";
import { translateSession } from "./translate.js";

/** What a route handler sends: a status and a JSON body. No Next types here. */
export interface RouteReply {
  status: number;
  body: unknown;
}

const ID_PATTERN = /^[A-Za-z0-9._-]{1,64}$/;
const OFFSET_PATTERN = /^\d{1,9}$/;
const BAD_QUERY = "Bad query.";
const FAILED = "Could not reach the ledger.";

const bad = (): RouteReply => ({ status: 400, body: { error: BAD_QUERY } });

/** A missing offset is 0; anything but plain digits is null. */
export function parseOffset(raw: string | null): number | null {
  if (raw === null) return 0;
  return OFFSET_PATTERN.test(raw) ? Number(raw) : null;
}

/** A short id of letters, digits, dot, dash and underscore; otherwise null. */
export function parseId(raw: string | null): string | null {
  return raw !== null && ID_PATTERN.test(raw) && raw !== "." && raw !== ".." ? raw : null;
}

/** Runs a loader; an API error keeps its code and message, anything else is a fixed text. */
async function reply(run: () => Promise<unknown>): Promise<RouteReply> {
  try {
    return { status: 200, body: await run() };
  } catch (e) {
    if (e instanceof ApiError) {
      return { status: e.code === "unknown_document" ? 404 : 502, body: { error: e.message } };
    }
    return { status: 502, body: { error: FAILED } };
  }
}

/** GET /api/actions?session=<id>&offset=<n>: one page of a session's actions. */
export async function handleActions(
  client: ApiClient,
  ledgerId: string,
  query: URLSearchParams,
): Promise<RouteReply> {
  const session = parseId(query.get("session"));
  const offset = parseOffset(query.get("offset"));
  if (session === null || offset === null) return bad();
  return reply(async () => {
    const doc = await client.document(ledgerId, "sessions", session);
    const ids = translateSession(revisionData(doc)).actions;
    return loadActionPage(client, ledgerId, ids, offset);
  });
}

/** GET /api/sessions?offset=<n>: the 10 sessions before index position `offset`. */
export async function handleSessions(
  client: ApiClient,
  ledgerId: string,
  query: URLSearchParams,
): Promise<RouteReply> {
  const offset = query.has("offset") ? parseOffset(query.get("offset")) : null;
  if (offset === null) return bad();
  return reply(async () => {
    const index = await readSessionIndex(client, ledgerId);
    return loadOlderSessions(client, ledgerId, index.slice(0, offset));
  });
}

/** GET /api/action?id=<id>: the detail of one action. */
export async function handleAction(
  client: ApiClient,
  ledgerId: string,
  query: URLSearchParams,
): Promise<RouteReply> {
  const id = parseId(query.get("id"));
  if (id === null) return bad();
  return reply(() => loadAction(client, ledgerId, id));
}
