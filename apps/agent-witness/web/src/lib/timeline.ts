import { ApiError, type ApiClient, type RevisionJson } from "@kyrbeis/console-kit";
import { translateAction, translateSession, type ActionView } from "./translate.js";

export const INDEX_ID = "00000000-0000-0000-0000-000000000001";
export const DEFAULT_LEDGER = "witness";
export const MAX_CONCURRENT = 8;

export interface TimelineAction extends ActionView {
  id: string;
}

export interface TimelineSession {
  id: string;
  state: string;
  startedAt: string;
  stoppedAt: string | null;
  actions: TimelineAction[];
}

export interface Timeline {
  sessions: TimelineSession[];
}

/** Returns the document data of a revision: the `data` member of its canonical body. */
export function revisionData(rev: RevisionJson): unknown {
  const canonical = rev.canonical;
  if (typeof canonical !== "object" || canonical === null) {
    throw new Error("malformed revision: canonical");
  }
  return (canonical as Record<string, unknown>)["data"];
}

/** Runs at most `limit` tasks at once across every caller that shares the returned function. */
function limiter(limit: number): <T>(task: () => Promise<T>) => Promise<T> {
  let active = 0;
  const waiting: Array<() => void> = [];
  const release = () => {
    active -= 1;
    waiting.shift()?.();
  };
  return async <T>(task: () => Promise<T>) => {
    if (active >= limit) await new Promise<void>((resolve) => waiting.push(resolve));
    active += 1;
    try {
      return await task();
    } finally {
      release();
    }
  };
}

function indexSessions(data: unknown): string[] {
  const sessions =
    typeof data === "object" && data !== null
      ? (data as Record<string, unknown>)["sessions"]
      : undefined;
  if (!Array.isArray(sessions) || !sessions.every((s) => typeof s === "string")) {
    throw new Error("malformed index: sessions");
  }
  return sessions as string[];
}

export async function loadTimeline(
  client: ApiClient,
  ledgerId: string = DEFAULT_LEDGER,
): Promise<Timeline> {
  const run = limiter(MAX_CONCURRENT);
  const read = (table: string, id: string) =>
    run(async () => revisionData(await client.document(ledgerId, table, id)));

  let ids: string[];
  try {
    ids = indexSessions(await read("sessions", INDEX_ID));
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_document") return { sessions: [] };
    throw e;
  }

  const sessions = await Promise.all(
    ids.map(async (sid): Promise<TimelineSession> => {
      const session = translateSession(await read("sessions", sid));
      const actions = await Promise.all(
        session.actions.map(
          async (aid): Promise<TimelineAction> => ({
            id: aid,
            ...translateAction(await read("actions", aid)),
          }),
        ),
      );
      return {
        id: sid,
        state: session.state,
        startedAt: session.startedAt,
        stoppedAt: session.stoppedAt,
        actions,
      };
    }),
  );
  return { sessions };
}
