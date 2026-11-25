// Tests for loadAction (task 12.3; proves W9.4). No network: a fake fetch serves routes.

import { createApiClient } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";
import { loadAction } from "../src/lib/detail.js";

const BASE = "https://api.example.test";
const L = "witness";
const root = (c: string) => c.repeat(64);

type Route = { status?: number; body: unknown };

function fakeFetch(routes: Record<string, Route>) {
  const calls: { url: string; method: string | undefined }[] = [];
  const fetchImpl = (async (input: unknown, init?: RequestInit) => {
    const url = String(input);
    calls.push({ url, method: init?.method });
    const route = routes[url];
    const body = route ? route.body : { error: "unknown_anchor", message: "none" };
    return new Response(JSON.stringify(body), { status: route ? (route.status ?? 200) : 404 });
  }) as typeof fetch;
  return { fetchImpl, calls };
}

const rev = (seq: number, version: number) => ({
  seq,
  table: "actions",
  document_id: "x1",
  version,
  deleted: false,
  superseded: false,
  leaf_hash: root("d"),
  canonical: { data: { kind: "action" } },
});
const digest = (id: string, tip_seq: number) => ({
  id,
  tip_seq,
  tree_size: tip_seq + 1,
  root: root("e"),
  issued_at: "2026-01-01T00:00:00Z",
});
const inclusion = { leaf_index: 5, tree_size: 10, leaf_hash: root("d"), path: [root("f")] };
const anchor = {
  digest_id: "d2",
  ledger: L,
  root: root("e"),
  version: 1,
  attempts: 0,
  requested_at: 1,
  submitted_at: null,
  state: "pending",
};
const historyUrl = `${BASE}/ledgers/${L}/documents/actions/x1/history`;
const digestsUrl = `${BASE}/ledgers/${L}/digests`;

describe("loadAction", () => {
  it("picks the smallest digest with tip_seq >= revision seq", async () => {
    const { fetchImpl, calls } = fakeFetch({
      [historyUrl]: { body: [rev(3, 1), rev(5, 2)] },
      [digestsUrl]: { body: [digest("d3", 9), digest("d1", 4), digest("d2", 5), digest("d4", 7)] },
      [`${BASE}/ledgers/${L}/proofs/inclusion?seq=5&digest=d2`]: { body: inclusion },
      [`${BASE}/ledgers/${L}/anchors/d2`]: { body: anchor },
    });
    const d = await loadAction(createApiClient(BASE, fetchImpl), L, "x1");
    expect(d.history.map((r) => r.version)).toEqual([1, 2]);
    expect(d.digest?.id).toBe("d2");
    expect(d.proof).toEqual(inclusion);
    expect(d.anchor).toEqual(anchor);
    for (const c of calls) expect(c.method).toBe("GET");
  });

  it("leaves proof and anchor absent when no digest covers the revision", async () => {
    const { fetchImpl, calls } = fakeFetch({
      [historyUrl]: { body: [rev(8, 1)] },
      [digestsUrl]: { body: [digest("d1", 4)] },
    });
    const d = await loadAction(createApiClient(BASE, fetchImpl), L, "x1");
    expect(d.history).toHaveLength(1);
    expect(d.digest).toBeUndefined();
    expect(d.proof).toBeUndefined();
    expect(d.anchor).toBeUndefined();
    expect(calls).toHaveLength(2);
  });

  it("treats unknown_anchor as an absent anchor and keeps the proof", async () => {
    const { fetchImpl } = fakeFetch({
      [historyUrl]: { body: [rev(2, 1)] },
      [digestsUrl]: { body: [digest("d1", 2)] },
      [`${BASE}/ledgers/${L}/proofs/inclusion?seq=2&digest=d1`]: { body: inclusion },
      [`${BASE}/ledgers/${L}/anchors/d1`]: {
        status: 404,
        body: { error: "unknown_anchor", message: "none" },
      },
    });
    const d = await loadAction(createApiClient(BASE, fetchImpl), L, "x1");
    expect(d.proof).toEqual(inclusion);
    expect(d.anchor).toBeUndefined();
  });
});
