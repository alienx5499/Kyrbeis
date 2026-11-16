"use client";
import { useCallback, useState } from "react";
import type { ActionPage, ActionRow } from "../../lib/actions.js";
import type { ActionDetail } from "../../lib/detail.js";
import type { HomeData } from "../../lib/home.js";
import type { OlderSessions, SessionChip } from "../../lib/sessions.js";
import { fetchAction, fetchActions, fetchSessions } from "../../lib/webFetch.js";

/** The three browser calls; tests pass fakes. */
export interface HomeFetchers {
  fetchActions: (sessionId: string, offset: number) => Promise<ActionPage>;
  fetchSessions: (offset: number) => Promise<OlderSessions>;
  fetchAction: (id: string) => Promise<ActionDetail>;
}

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
  const [chips, setChips] = useState(initial.chips);
  const [olderIds, setOlderIds] = useState(initial.olderIds);
  const [selectedId, setSelectedId] = useState(initial.selected?.sessionId ?? "");
  const [actions, setActions] = useState<ActionRow[]>(initial.selected?.actions ?? []);
  const [nextOffset, setNextOffset] = useState(initial.selected?.nextOffset ?? null);
  const [selectedActionId, setSelectedActionId] = useState<string | null>(
    initial.selected?.actions[0]?.id ?? null,
  );
  const [detail, setDetail] = useState(initial.detail);
  const [error, setError] = useState(false);
  const [busy, setBusy] = useState(false);

  const guard = useCallback(async (work: () => Promise<void>) => {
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

  const selectAction = useCallback(
    (id: string) =>
      guard(async () => {
        const next = await api.fetchAction(id);
        setSelectedActionId(id);
        setDetail(next);
      }),
    [api, guard],
  );

  const selectSession = useCallback(
    (id: string) =>
      guard(async () => {
        const first = await api.fetchActions(id, 0);
        const firstId = first.actions[0]?.id ?? null;
        const next = firstId === null ? null : await api.fetchAction(firstId);
        setSelectedId(id);
        setActions(first.actions);
        setNextOffset(first.nextOffset);
        setSelectedActionId(firstId);
        setDetail(next);
      }),
    [api, guard],
  );

  const showMore = useCallback(
    () =>
      guard(async () => {
        if (nextOffset === null) return;
        const more = await api.fetchActions(selectedId, nextOffset);
        setActions((cur) => [...cur, ...more.actions]);
        setNextOffset(more.nextOffset);
      }),
    [api, guard, nextOffset, selectedId],
  );

  const showOlder = useCallback(
    () =>
      guard(async () => {
        const older = await api.fetchSessions(olderIds.length);
        setChips((cur) => [...cur, ...older.chips]);
        setOlderIds(older.olderIds);
      }),
    [api, guard, olderIds.length],
  );

  return {
    chips,
    olderIds,
    selectedId,
    actions,
    nextOffset,
    selectedActionId,
    detail,
    error,
    busy,
    selectSession,
    selectAction,
    showOlder,
    showMore,
  };
}
