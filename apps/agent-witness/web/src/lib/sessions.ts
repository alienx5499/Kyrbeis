import { type ApiClient, ApiError, type DigestJson, smallestCovering } from "@kyrbeis/console-kit";
import { type Limited, limiter } from "./limit.js";
import { INDEX_ID, revisionData } from "./timeline.js";
import { translateSession } from "./translate.js";

export const CHIP_COUNT = 10;

export interface SessionChip {
  id: string;
  startedAt: string;
  stoppedAt: string | null;
  mark: "sealed" | "waiting";
  actionIds: string[];
}

export interface ChipsResult {
  chips: SessionChip[];
  lastBlock: number | null;
}

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const hhmm = (d: Date) =>
  `${String(d.getUTCHours()).padStart(2, "0")}:${String(d.getUTCMinutes()).padStart(2, "0")}`;

const dayOf = (d: Date) => `${d.getUTCDate()} ${MONTHS[d.getUTCMonth()]}`;

/**
 * "15 Nov 13:09-14:02 · 1,000 actions" in UTC; past midnight "16 Nov 17:07 to 17 Nov 07:14".
 * A session still open shows only its start.
 */
export function chipLabel(first: string, last: string | null, count: number): string {
  const a = new Date(first);
  const b = last === null ? null : new Date(last);
  const day = dayOf(a);
  const range =
    b === null
      ? hhmm(a)
      : dayOf(b) === day
        ? `${hhmm(a)}-${hhmm(b)}`
        : `${hhmm(a)} to ${dayOf(b)} ${hhmm(b)}`;
  const noun = count === 1 ? "action" : "actions";
  return `${day} ${range} \u00b7 ${count.toLocaleString("en-US")} ${noun}`;
}

/** The index lists sessions in write order, oldest first; null when the ledger has none yet. */
export async function readSessionIndex(
  client: ApiClient,
  ledgerId: string,
  run: Limited = limiter(),
): Promise<string[]> {
  try {
    const data = revisionData(await run(() => client.document(ledgerId, "sessions", INDEX_ID)));
    const sessions =
      typeof data === "object" && data !== null
        ? (data as Record<string, unknown>).sessions
        : undefined;
    if (!Array.isArray(sessions) || !sessions.every((s) => typeof s === "string")) {
      throw new Error("malformed index: sessions");
    }
    return sessions as string[];
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_document") return [];
    throw e;
  }
}

/** Reads the session documents of `ids` and returns chips in the same order, plus one anchor read per distinct covering digest. */
export async function loadChips(
  client: ApiClient,
  ledgerId: string,
  ids: string[],
  run: Limited = limiter(),
): Promise<ChipsResult> {
  if (ids.length === 0) return { chips: [], lastBlock: null };
  const [docs, digests] = await Promise.all([
    Promise.all(ids.map((id) => run(() => client.document(ledgerId, "sessions", id)))),
    run(() => client.digests(ledgerId)),
  ]);
  const covering: Array<DigestJson | undefined> = docs.map((d) => smallestCovering(digests, d.seq));
  const distinct = [...new Set(covering.flatMap((d) => (d ? [d.id] : [])))];
  const confirmed = new Map<string, number>();
  await Promise.all(
    distinct.map(async (digestId) => {
      try {
        const anchor = await run(() => client.anchor(ledgerId, digestId));
        if (anchor.state === "confirmed") confirmed.set(digestId, anchor.bitcoin_height);
      } catch (e) {
        if (!(e instanceof ApiError && e.code === "unknown_anchor")) throw e;
      }
    }),
  );
  const chips = docs.map((doc, i): SessionChip => {
    const s = translateSession(revisionData(doc));
    const digest = covering[i];
    const id = ids[i];
    if (id === undefined) throw new Error("session id missing for document");
    return {
      id,
      startedAt: s.startedAt,
      stoppedAt: s.stoppedAt,
      mark: digest !== undefined && confirmed.has(digest.id) ? "sealed" : "waiting",
      actionIds: s.actions,
    };
  });
  const heights = [...confirmed.values()];
  return { chips, lastBlock: heights.length > 0 ? Math.max(...heights) : null };
}

/** Splits index ids into the newest `CHIP_COUNT` (newest first) and the older ids (oldest first). */
export function splitTail(ids: string[]): { newest: string[]; olderIds: string[] } {
  const cut = Math.max(0, ids.length - CHIP_COUNT);
  return { newest: ids.slice(cut).reverse(), olderIds: ids.slice(0, cut) };
}

export interface OlderSessions extends ChipsResult {
  olderIds: string[];
}

/** "Show older": the next 10 sessions before the ones already shown. */
export async function loadOlderSessions(
  client: ApiClient,
  ledgerId: string,
  olderIds: string[],
): Promise<OlderSessions> {
  const { newest, olderIds: rest } = splitTail(olderIds);
  return { ...(await loadChips(client, ledgerId, newest)), olderIds: rest };
}
