import {
  type ApiClient,
  ApiError,
  anchorOrNull,
  type DigestJson,
  MALFORMED,
  smallestCovering,
} from "@kyrbeis/console-kit";
import { type Limited, limiter } from "./limit.js";
import { INDEX_ID, revisionData } from "./timeline.js";
import { translateSession } from "./translate.js";

export const CHIP_COUNT = 10;

export interface SessionChip {
  id: string;
  startedAt: string;
  stoppedAt: string | null;
  mark: "sealed" | "waiting";
  /** Only the count is sent to the browser; the ids stay on the server (the route re-reads them). */
  actionCount: number;
}

export interface ChipsResult {
  chips: SessionChip[];
  lastBlock: number | null;
}

/** Server side only: each chip's action ids, in chip order, and the digests already read. */
export interface LoadedChips extends ChipsResult {
  actionIds: string[][];
  digests: DigestJson[];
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
      throw MALFORMED;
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
): Promise<LoadedChips> {
  if (ids.length === 0) return { chips: [], lastBlock: null, actionIds: [], digests: [] };
  const [docs, digests] = await Promise.all([
    Promise.all(ids.map((id) => run(() => client.document(ledgerId, "sessions", id)))),
    run(() => client.digests(ledgerId)),
  ]);
  const covering: Array<DigestJson | undefined> = docs.map((d) => smallestCovering(digests, d.seq));
  const distinct = [...new Set(covering.flatMap((d) => (d ? [d.id] : [])))];
  const confirmed = new Map<string, number>();
  await Promise.all(
    distinct.map(async (digestId) => {
      const anchor = await anchorOrNull(run(() => client.anchor(ledgerId, digestId)));
      if (anchor?.state === "confirmed") confirmed.set(digestId, anchor.bitcoin_height);
    }),
  );
  const sessions = docs.map((doc) => translateSession(revisionData(doc)));
  const chips = sessions.map((s, i): SessionChip => {
    const digest = covering[i];
    const id = ids[i];
    if (id === undefined) throw new Error("session id missing for document");
    return {
      id,
      startedAt: s.startedAt,
      stoppedAt: s.stoppedAt,
      mark: digest !== undefined && confirmed.has(digest.id) ? "sealed" : "waiting",
      actionCount: s.actions.length,
    };
  });
  const heights = [...confirmed.values()];
  return {
    chips,
    lastBlock: heights.length > 0 ? Math.max(...heights) : null,
    actionIds: sessions.map((s) => s.actions),
    digests,
  };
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
  const { chips, lastBlock } = await loadChips(client, ledgerId, newest);
  return { chips, lastBlock, olderIds: rest };
}
