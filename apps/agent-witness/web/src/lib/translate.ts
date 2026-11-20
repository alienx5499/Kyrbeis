import { MALFORMED, record, str } from "@kyrbeis/console-kit";
import type { PathKind } from "./pathLabel.js";

export interface ActionView {
  tool: string;
  path: string;
  pathKind: PathKind;
  at: string;
  status: string;
}

export interface SessionView {
  state: string;
  startedAt: string;
  stoppedAt: string | null;
  actions: string[];
}

const STATES: Record<string, PathKind> = {
  no_file: "none",
  outside_repo: "outside",
  redacted: "redacted",
};

function pathKindOf(path: string | null, state: unknown): PathKind {
  if (typeof path === "string") return path === "[redacted]" ? "redacted" : "path";
  if (typeof state === "string" && Object.hasOwn(STATES, state)) return STATES[state] as PathKind;
  return "redacted";
}

export function translateAction(data: unknown): ActionView {
  const r = record(data, "action");
  const path = r.path;
  if (path !== null && typeof path !== "string") throw MALFORMED;
  const pathKind = pathKindOf(path, r.path_state);
  return {
    tool: str(r, "tool", "action"),
    path: pathKind === "path" ? (path as string) : "redacted",
    pathKind,
    at: str(r, "at", "action"),
    status: str(r, "status", "action"),
  };
}

export function translateSession(data: unknown): SessionView {
  const r = record(data, "session");
  const actions = r.actions;
  if (!Array.isArray(actions) || !actions.every((a) => typeof a === "string")) {
    throw MALFORMED;
  }
  const stopped = r.stopped_at;
  if (stopped !== undefined && stopped !== null && typeof stopped !== "string") {
    throw MALFORMED;
  }
  return {
    state: str(r, "state", "session"),
    startedAt: str(r, "started_at", "session"),
    stoppedAt: stopped ?? null,
    actions: [...actions] as string[],
  };
}
