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
 * Loads everything Home needs in a fixed number of requests (at most 76): the index,
 * the newest 10 sessions, digests, their anchors, the first 50 actions of the newest
 * session and the detail of its first action. JSON-serialisable; called by the page,
 * never from a render.
 */
export async function loadHome(
  client: ApiClient,
  ledgerId: string = DEFAULT_LEDGER,
): Promise<HomeData> {
  const run = limiter();
  const ids = await readSessionIndex(client, ledgerId, run);
  const { newest, olderIds } = splitTail(ids);
  const { chips, lastBlock } = await loadChips(client, ledgerId, newest, run);
  const first = chips[0];
  const stats: HomeStats = {
    sessions: ids.length,
    actions: chips.reduce((n, c) => n + c.actionIds.length, 0),
    capped: olderIds.length > 0,
    lastBlock,
  };
  if (first === undefined) return { stats, chips, olderIds, selected: null, detail: null };

  const page = await loadActionPage(client, ledgerId, first.actionIds, 0, run);
  const firstAction = page.actions[0];
  const detail =
    firstAction === undefined ? null : await loadAction(client, ledgerId, firstAction.id);
  return { stats, chips, olderIds, selected: { sessionId: first.id, ...page }, detail };
}
