// Shared fixtures for the web component tests (task 13.1). No network: the fake
// fetch serves canned JSON from a route table.
import { createClient } from "../../src/lib/client.js";
import type { ActionDetail } from "../../src/lib/detail.js";
import type { Timeline } from "../../src/lib/timeline.js";
import { loadTimeline } from "../../src/lib/timeline.js";

export const BASE = "https://api.example.test";
export const L = "witness";
export const INDEX = "00000000-0000-0000-0000-000000000001";
export const hex = (c: string) => c.repeat(64);
export const docUrl = (table: string, id: string) =>
  `${BASE}/ledgers/${L}/documents/${table}/${id}`;

export type Route = { status?: number; body: unknown };

export function fakeFetch(routes: Record<string, Route>): typeof fetch {
  return (async (input: unknown) => {
    const route = routes[String(input)];
    const body = route ? route.body : { error: "unknown_document", message: "none" };
    return new Response(JSON.stringify(body), { status: route ? (route.status ?? 200) : 404 });
  }) as typeof fetch;
}

const rev = (data: unknown) => ({ version: 1, canonical: { data } });

/** Two sessions: s1 has a repo-path action then a redacted one; s2 has one. */
export const filledRoutes: Record<string, Route> = {
  [docUrl("sessions", INDEX)]: { body: rev({ sessions: ["s1", "s2"] }) },
  [docUrl("sessions", "s1")]: {
    body: rev({
      state: "stopped",
      started_at: "2026-01-01T10:00:00Z",
      stopped_at: "2026-01-01T10:05:00Z",
      actions: ["a1", "a2"],
    }),
  },
  [docUrl("sessions", "s2")]: {
    body: rev({
      state: "started",
      started_at: "2026-01-02T09:00:00Z",
      stopped_at: null,
      actions: ["a3"],
    }),
  },
  [docUrl("actions", "a1")]: {
    body: rev({ tool: "fsWrite", path: "src/main.rs", at: "2026-01-01T10:01:00Z", status: "recorded" }),
  },
  [docUrl("actions", "a2")]: {
    body: rev({ tool: "readFile", path: null, at: "2026-01-01T10:02:00Z", status: "recorded" }),
  },
  [docUrl("actions", "a3")]: {
    body: rev({ tool: "shell", path: "docs/notes.md", at: "2026-01-02T09:01:00Z", status: "recorded" }),
  },
};

export function clientFor(routes: Record<string, Route>) {
  return createClient(BASE, fakeFetch(routes));
}

export async function filledTimeline(): Promise<Timeline> {
  return loadTimeline(clientFor(filledRoutes), L);
}

const anchorBase = {
  digest_id: "d1",
  ledger: L,
  root: hex("e"),
  version: 1,
  attempts: 0,
  requested_at: 1,
  submitted_at: null,
};

export const longPath = `src/${"very-long-directory-name/".repeat(12)}file.rs`;

export function detailWith(over: Partial<ActionDetail> = {}): ActionDetail {
  const revision = {
    seq: 5,
    table: "actions",
    document_id: "a1",
    version: 2,
    deleted: false,
    superseded: false,
    leaf_hash: hex("d"),
    canonical: {
      data: { tool: "fsWrite" },
      meta: { actor: "agent-witness", reason: "second look", at: "2026-01-01T10:03:00Z" },
    },
  };
  const first = { ...revision, seq: 4, version: 1, superseded: true };
  return {
    history: [first, revision],
    revision,
    digest: { id: "d1", tip_seq: 6, tree_size: 7, root: hex("e"), issued_at: "2026-01-01T11:00:00Z" },
    proof: { leaf_index: 5, tree_size: 7, leaf_hash: hex("d"), path: [hex("f")] },
    anchor: { ...anchorBase, state: "pending" },
    ...over,
  };
}
