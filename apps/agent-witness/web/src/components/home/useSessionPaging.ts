"use client";
import { useCallback, useEffect, useState } from "react";
import type { ActionPage, ActionRow } from "../../lib/actions.js";
import type { HomeData } from "../../lib/home.js";
import type { SessionChip } from "../../lib/sessions.js";
import type { Guard, HomeFetchers } from "./useHome.js";

export interface SessionPaging {
  chips: SessionChip[];
  olderIds: string[];
  selectedId: string;
  actions: ActionRow[];
  nextOffset: number | null;
  showOlder: () => void;
  showMore: () => void;
  /** Shows a session's first page; the caller has fetched it. */
  showSession: (id: string, first: ActionPage) => void;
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

/** The session chips and the selected session's pages of actions. */
export function useSessionPaging(
  initial: HomeData,
  api: Pick<HomeFetchers, "fetchActions" | "fetchSessions">,
  guard: Guard,
): SessionPaging {
  const [chips, setChips] = useState(initial.chips);
  const [olderIds, setOlderIds] = useState(initial.olderIds);
  const [selectedId, setSelectedId] = useState(initial.selected?.sessionId ?? "");
  const [actions, setActions] = useState<ActionRow[]>(initial.selected?.actions ?? []);
  const [nextOffset, setNextOffset] = useState(initial.selected?.nextOffset ?? null);
  const [expanded, setExpanded] = useState(false);
  const phone = usePhone();
  const hidden = phone && !expanded ? chips.slice(PHONE_CHIPS) : [];

  const showSession = useCallback((id: string, first: ActionPage) => {
    setSelectedId(id);
    setActions(first.actions);
    setNextOffset(first.nextOffset);
  }, []);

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
    showOlder,
    showMore,
    showSession,
  };
}
