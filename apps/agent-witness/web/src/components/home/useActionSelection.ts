"use client";
import { useCallback, useState } from "react";
import type { ActionDetail } from "../../lib/detail.js";
import type { HomeData } from "../../lib/home.js";
import type { Guard, HomeFetchers } from "./useHome.js";

export interface ActionSelection {
  selectedActionId: string | null;
  detail: ActionDetail | null;
  selectAction: (id: string) => void;
  /** Shows an action and its detail; the caller has fetched them. */
  showAction: (id: string | null, detail: ActionDetail | null) => void;
}

/** The selected action and its proof detail. */
export function useActionSelection(
  initial: HomeData,
  fetchAction: HomeFetchers["fetchAction"],
  guard: Guard,
): ActionSelection {
  const [selectedActionId, setSelectedActionId] = useState<string | null>(
    initial.selected?.actions[0]?.id ?? null,
  );
  const [detail, setDetail] = useState(initial.detail);

  const showAction = useCallback((id: string | null, next: ActionDetail | null) => {
    setSelectedActionId(id);
    setDetail(next);
  }, []);

  const selectAction = useCallback(
    (id: string) => guard(async () => showAction(id, await fetchAction(id))),
    [fetchAction, guard, showAction],
  );

  return { selectedActionId, detail, selectAction, showAction };
}
