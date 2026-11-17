import type { ApiClient } from "@kyrbeis/console-kit";
import { type Limited, limiter } from "./limit.js";
import { revisionData } from "./timeline.js";
import { type ActionView, translateAction } from "./translate.js";

export const ACTION_PAGE_SIZE = 50;

export interface ActionRow extends ActionView {
  id: string;
}

/** One page of a session's actions; `nextOffset` is null on the last page. */
export interface ActionPage {
  actions: ActionRow[];
  nextOffset: number | null;
}

/**
 * Reads one page of at most 50 action documents (one request each, since no batch
 * read exists), through the shared limiter, keeping the stored order.
 */
export async function loadActionPage(
  client: ApiClient,
  ledgerId: string,
  actionIds: string[],
  offset: number,
  run: Limited = limiter(),
): Promise<ActionPage> {
  const start = Math.max(0, Math.floor(offset));
  const end = Math.min(actionIds.length, start + ACTION_PAGE_SIZE);
  const actions = await Promise.all(
    actionIds.slice(start, end).map((id) =>
      run(
        async (): Promise<ActionRow> => ({
          id,
          ...translateAction(revisionData(await client.document(ledgerId, "actions", id))),
        }),
      ),
    ),
  );
  return { actions, nextOffset: end < actionIds.length ? end : null };
}
