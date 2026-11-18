"use client";
import { useCallback, useEffect, useState } from "react";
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

const PHONE_QUERY = "(max-width: 640px)";
const PHONE_CHIPS = 4;

/** True at 640px or less; false on the server and where matchMedia is missing. */
function usePhone(): boolean {
  const [phone, setPhone] = useState(false);
  useEffect(() => {
    if (typeof window === "undefined" || typeof window.matchMedia !== "function") return;
    const mq = window.matchMedia(PHONE_QUERY);
    const sync = () => setPhone(mq.matches);
    sync();
    mq.addEventListener?.("change", sync);
    return () => mq.removeEventListener?.("change", sync);
  }, []);
  return phone;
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
  const [expanded, setExpanded] = useState(false);
  const phone = usePhone();
  const hidden = phone && !expanded ? chips.slice(PHONE_CHIPS) : [];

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
        if (hidden.length > 0) {
          setExpanded(true);
          return;
        }
        const older = await api.fetchSessions(olderIds.length);
        setChips((cur) => [...cur, ...older.chips]);
        setOlderIds(older.olderIds);
      }),
    [api, guard, hidden.length, olderIds.length],
  );

  return {
    chips: hidden.length > 0 ? chips.slice(0, PHONE_CHIPS) : chips,
    // On a phone the chips not yet shown count as older, so "show older" appears.
    olderIds: [...hidden.map((c) => c.id), ...olderIds],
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
