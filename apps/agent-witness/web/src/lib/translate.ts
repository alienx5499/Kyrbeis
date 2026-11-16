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

function record(data: unknown, what: string): Record<string, unknown> {
  if (typeof data !== "object" || data === null || Array.isArray(data)) {
    throw new Error(`malformed ${what}`);
  }
  return data as Record<string, unknown>;
}

function str(r: Record<string, unknown>, key: string, what: string): string {
  const v = r[key];
  if (typeof v !== "string") throw new Error(`malformed ${what}: ${key}`);
  return v;
}

export function translateAction(data: unknown): ActionView {
  const r = record(data, "action");
  const path = r["path"];
  if (path !== null && typeof path !== "string") throw new Error("malformed action: path");
  return {
    tool: str(r, "tool", "action"),
    path: path === null ? "redacted" : path,
    pathKind: path === null ? "redacted" : "path",
    at: str(r, "at", "action"),
    status: str(r, "status", "action"),
  };
}

export function translateSession(data: unknown): SessionView {
  const r = record(data, "session");
  const actions = r["actions"];
  if (!Array.isArray(actions) || !actions.every((a) => typeof a === "string")) {
    throw new Error("malformed session: actions");
  }
  const stopped = r["stopped_at"];
  if (stopped !== undefined && stopped !== null && typeof stopped !== "string") {
    throw new Error("malformed session: stopped_at");
  }
  return {
    state: str(r, "state", "session"),
    startedAt: str(r, "started_at", "session"),
    stoppedAt: stopped ?? null,
    actions: [...actions] as string[],
  };
}
