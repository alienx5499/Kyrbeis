import type { ApiClient } from "@kyrbeis/console-kit";
import { type ActionPage, loadActionPage } from "./actions.js";
import { type ActionDetail, loadAction } from "./detail.js";
import { limiter } from "./limit.js";
import { loadChips, readSessionIndex, type SessionChip, splitTail } from "./sessions.js";
import { DEFAULT_LEDGER } from "./timeline.js";

export interface HomeStats {
  sessions: number;
  actions: number;
  capped: boolean;
  lastBlock: number | null;
}

export interface HomeData {
  stats: HomeStats;
  chips: SessionChip[];
  olderIds: string[];
  /** Null while the ledger has no sessions. */
  selected: ({ sessionId: string } & ActionPage) | null;
  /** Detail of the first selected action; null when there is none. */
  detail: ActionDetail | null;
}

/**
 * Loads everything Home needs in a fixed number of requests (at most 45), all through one
 * limiter: the index; the newest 10 sessions with the digests; their anchors; then, together,
 * the first page of the newest session's actions and the detail of its first action (history,
 * proof, anchor; the digests are passed through). JSON-serialisable; chips carry counts, not
 * ids. Called by the page, never from a render.
 */
export async function loadHome(
  client: ApiClient,
  ledgerId: string = DEFAULT_LEDGER,
): Promise<HomeData> {
  const run = limiter();
  const ids = await readSessionIndex(client, ledgerId, run);
  const { newest, olderIds } = splitTail(ids);
  const { chips, lastBlock, actionIds, digests } = await loadChips(client, ledgerId, newest, run);
  const first = chips[0];
  const stats: HomeStats = {
    sessions: ids.length,
    actions: chips.reduce((n, c) => n + c.actionCount, 0),
    capped: olderIds.length > 0,
    lastBlock,
  };
  if (first === undefined) return { stats, chips, olderIds, selected: null, detail: null };

  const firstIds = actionIds[0] ?? [];
  const firstActionId = firstIds[0];
  // The detail goes first in the limiter queue: it is the longer chain (2 waves).
  const [detail, page] = await Promise.all([
    firstActionId === undefined
      ? null
      : loadAction(client, ledgerId, firstActionId, { digests, run }),
    loadActionPage(client, ledgerId, firstIds, 0, run),
  ]);
  return { stats, chips, olderIds, selected: { sessionId: first.id, ...page }, detail };
}
