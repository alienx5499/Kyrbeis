"use client";
import { useCallback, useState } from "react";
import type { ActionPage, ActionRow } from "../../lib/actions.js";
import type { ActionDetail } from "../../lib/detail.js";
import type { HomeData } from "../../lib/home.js";
import type { OlderSessions, SessionChip } from "../../lib/sessions.js";
import { fetchAction, fetchActions, fetchSessions } from "../../lib/webFetch.js";
import { useActionSelection } from "./useActionSelection.js";
import { useSessionPaging } from "./useSessionPaging.js";

/** The three browser calls; tests pass fakes. */
export interface HomeFetchers {
  fetchActions: (sessionId: string, offset: number) => Promise<ActionPage>;
  fetchSessions: (offset: number) => Promise<OlderSessions>;
  fetchAction: (id: string) => Promise<ActionDetail>;
}

/** Runs one call with the shared busy and error flags. */
export type Guard = (work: () => Promise<void>) => Promise<void>;

const REAL: HomeFetchers = { fetchActions, fetchSessions, fetchAction };

export interface HomeState {
  chips: SessionChip[];
  olderIds: string[];
  selectedId: string;
  actions: ActionRow[];
  nextOffset: number | null;
  selectedActionId: string | null;
  detail: ActionDetail | null;
  error: boolean;
  busy: boolean;
  selectSession: (id: string) => void;
  selectAction: (id: string) => void;
  showOlder: () => void;
  showMore: () => void;
}

/** Client state for the record section: all fetching happens in event handlers, never in a render. */
export function useHome(initial: HomeData, api: HomeFetchers = REAL): HomeState {
  const [error, setError] = useState(false);
  const [busy, setBusy] = useState(false);

  const guard = useCallback<Guard>(async (work) => {
    setBusy(true);
    setError(false);
    try {
      await work();
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }, []);

  const { showSession, ...paging } = useSessionPaging(initial, api, guard);
  const { showAction, ...selection } = useActionSelection(initial, api.fetchAction, guard);

  // Both halves change only after both fetches succeed, so a failure leaves the view as it was.
  const selectSession = useCallback(
    (id: string) =>
      guard(async () => {
        const first = await api.fetchActions(id, 0);
        const firstId = first.actions[0]?.id ?? null;
        const next = firstId === null ? null : await api.fetchAction(firstId);
        showSession(id, first);
        showAction(firstId, next);
      }),
    [api, guard, showSession, showAction],
  );

  return { ...paging, ...selection, error, busy, selectSession };
}
