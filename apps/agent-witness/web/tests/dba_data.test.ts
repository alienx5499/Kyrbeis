// Tests for the Be the DBA data layer (task 11.1; proves D14.1, D14.2, D14.3).
// No network: a fake fetch serves routes and records each call.

import { createApiClient } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";
import { MAX_CONCURRENT } from "../src/lib/limit.js";
import { parseId } from "../src/lib/routes.js";
import { createSandbox } from "../src/lib/sandbox/create.js";
import { loadSandbox, MAX_PROOFS } from "../src/lib/sandbox/load.js";
import { DEMO_ROW_IDS, DEMO_TABLE, readRows } from "../src/lib/sandbox/rows.js";

const BASE = "https://api.example.test";
const SB = "sbx1";
const hex = (c: string) => c.repeat(64);

type Route = { status?: number; body: unknown };

function fakeFetch(routes: Record<string, Route>) {
  const calls: { url: string; method: string | undefined; init?: RequestInit }[] = [];
  const fetchImpl = (async (input: unknown, init?: RequestInit) => {
    const url = String(input);
    calls.push({ url, method: init?.method, init });
    const route = routes[url];
    const body = route ? route.body : { error: "unknown_document", message: "none" };
    return new Response(JSON.stringify(body), { status: route ? (route.status ?? 200) : 404 });
  }) as typeof fetch;
  return { fetchImpl, calls };
}

const rev = (seq: number, id: string, version: number, party: string, amount: string) => ({
  seq,
  table: DEMO_TABLE,
  document_id: id,
  version,
  deleted: false,
  superseded: false,
  leaf_hash: hex("d"),
  canonical: { data: { party, amount, transaction: `3131${seq}`, date: "2026-10-12" } },
});
const [A1, A2, A3] = DEMO_ROW_IDS;
const docUrl = (id: string) => `${BASE}/ledgers/${SB}/documents/${DEMO_TABLE}/${id}`;
const verifyUrl = `${BASE}/ledgers/${SB}/verify`;
const digestsUrl = `${BASE}/ledgers/${SB}/digests`;
const clean = { findings: [], incomplete: [], truncated: false, clean: true, complete: true };
const altered = {
  kind: "revision_altered",
  seq: 1,
  table: DEMO_TABLE,
  document_id: A2,
  version: 1,
  expected_leaf: hex("a"),
  actual_leaf: hex("b"),
};
const inclusion = { leaf_index: 1, tree_size: 4, leaf_hash: hex("b"), path: [hex("f")] };
const digest = {
  id: "g1",
  tip_seq: 3,
  tree_size: 4,
  root: hex("e"),
  issued_at: "2026-01-01T00:00:00Z",
};

const rows: Record<string, Route> = {
  [docUrl(A1)]: { body: rev(3, A1, 2, "Taylor Woodrow Infrastructure Limited", "145812547") },
  [docUrl(A2)]: { body: rev(1, A2, 1, "Royal Mail Group Ltd", "9409486") },
  [docUrl(A3)]: { body: rev(2, A3, 1, "Xerox (UK) Ltd", "24086415") },
};
const full: Record<string, Route> = {
  ...rows,
  [verifyUrl]: { body: { ...clean, clean: false, findings: [altered] } },
  [digestsUrl]: { body: [digest] },
  [`${BASE}/ledgers/${SB}/proofs/inclusion?seq=1&digest=g1`]: { body: inclusion },
};

describe("DEMO_ROW_IDS", () => {
  it("lists the twelve demo documents a1 to ac in journal order", () => {
    const tail = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "aa", "ab", "ac"];
    expect(DEMO_ROW_IDS).toEqual(tail.map((t) => `00000000-0000-4000-8000-0000000000${t}`));
  });
});

describe("createSandbox", () => {
  it("returns only { id } and sends no credentials", async () => {
    const { fetchImpl, calls } = fakeFetch({
      [`${BASE}/sandbox`]: { body: { sandbox_ledger_id: SB, notice: "n" } },
    });
    const out = await createSandbox(BASE, fetchImpl);
    expect(out).toEqual({ id: SB });
    expect(calls).toHaveLength(1);
    expect(calls[0]?.method).toBe("POST");
    expect(JSON.stringify(calls[0]?.init?.headers ?? {}).toLowerCase()).not.toContain(
      "authorization",
    );
  });

  it.each([
    [429, "sandbox_rate_limited"],
    [503, "sandbox_disabled"],
  ])("gives a short message for %i %s", async (status, code) => {
    const { fetchImpl } = fakeFetch({
      [`${BASE}/sandbox`]: { status, body: { error: code, message: "long server text" } },
    });
    const err = await createSandbox(BASE, fetchImpl).catch((e: unknown) => e);
    expect(err).toMatchObject({ code });
    const msg = (err as { message: string }).message;
    expect(msg.length).toBeGreaterThan(0);
    expect(msg.length).toBeLessThan(80);
    expect(msg).not.toContain("long server text");
  });
});

describe("parseId for sandbox ids", () => {
  it("accepts short plain ids and rejects the rest", () => {
    expect(parseId(SB)).toBe(SB);
    for (const bad of ["", "..", "a/b", "a b", "x".repeat(65), null]) {
      expect(parseId(bad)).toBeNull();
    }
  });
});

describe("loadSandbox", () => {
  it("reads rows from the constant ids and finds the altered row", async () => {
    const { fetchImpl, calls } = fakeFetch(full);
    const v = await loadSandbox(createApiClient(BASE, fetchImpl), SB);
    expect(v.rows.map((r) => r.documentId)).toEqual([A1, A2, A3]);
    expect(v.rows[1]).toMatchObject({
      party: "Royal Mail Group Ltd",
      amount: "9409486",
      transaction: "31311",
      date: "2026-10-12",
      version: 1,
    });
    expect(v.proofs).toHaveLength(1);
    expect(v.proofs[0]?.ref).toEqual({ table: DEMO_TABLE, document_id: A2, version: 1 });
    expect(v.proofs[0]?.proof).toEqual(inclusion);
    expect(v.proofs[0]?.digest?.id).toBe("g1");
    expect(calls.length).toBeLessThanOrEqual(1 + DEMO_ROW_IDS.length + 1 + MAX_PROOFS);
    for (const c of calls) expect(c.method).toBe("GET");
  });

  it("builds one inclusion proof per revision_altered finding", async () => {
    const second = { ...altered, seq: 2, document_id: A3, actual_leaf: hex("c") };
    const routes = {
      ...full,
      [verifyUrl]: { body: { ...clean, clean: false, findings: [altered, second] } },
      [`${BASE}/ledgers/${SB}/proofs/inclusion?seq=2&digest=g1`]: {
        body: { ...inclusion, leaf_index: 2 },
      },
    };
    const { fetchImpl } = fakeFetch(routes);
    const v = await loadSandbox(createApiClient(BASE, fetchImpl), SB);
    expect(v.proofs.map((p) => p.ref.document_id)).toEqual([A2, A3]);
    expect(v.proofs.map((p) => p.proof?.leaf_index)).toEqual([1, 2]);
  });

  it("keeps the request count fixed and bounded (verify + 12 rows + digests + at most 3 proofs)", async () => {
    // Four altered findings: only the first MAX_PROOFS (3) get a proof request.
    const many = [1, 2, 3, 4].map((seq) => ({
      ...altered,
      seq,
      document_id: [A1, A2, A3, A1][seq - 1],
      version: seq,
    }));
    const routes: Record<string, Route> = {
      ...full,
      [verifyUrl]: { body: { ...clean, clean: false, findings: many } },
    };
    for (const seq of [1, 2, 3, 4]) {
      routes[`${BASE}/ledgers/${SB}/proofs/inclusion?seq=${seq}&digest=g1`] = { body: inclusion };
    }
    const { fetchImpl, calls } = fakeFetch(routes);
    const v = await loadSandbox(createApiClient(BASE, fetchImpl), SB);
    expect(MAX_PROOFS).toBe(3);
    expect(v.proofs).toHaveLength(MAX_PROOFS);
    expect(calls.filter((c) => c.url.includes("/proofs/"))).toHaveLength(MAX_PROOFS);
    expect(calls).toHaveLength(1 + DEMO_ROW_IDS.length + 1 + MAX_PROOFS);
  });

  it("drops a row whose document is unknown", async () => {
    const partial = { ...full };
    delete partial[docUrl(A3)];
    const { fetchImpl } = fakeFetch(partial);
    const v = await loadSandbox(createApiClient(BASE, fetchImpl), SB);
    expect(v.rows.map((r) => r.documentId)).toEqual([A1, A2]);
  });

  it("gives the report only when there is no revision_altered finding", async () => {
    const { fetchImpl, calls } = fakeFetch({ ...rows, [verifyUrl]: { body: clean } });
    const v = await loadSandbox(createApiClient(BASE, fetchImpl), SB);
    expect(v.report).toEqual(clean);
    expect(v.proofs).toEqual([]);
    expect(calls.some((c) => c.url.includes("/proofs/"))).toBe(false);
  });
});

describe("readRows_bounded_concurrency", () => {
  it("keeps at most MAX_CONCURRENT demo-row reads in flight", async () => {
    let active = 0;
    let peak = 0;
    const fetchImpl = (async () => {
      active += 1;
      peak = Math.max(peak, active);
      await new Promise((r) => setTimeout(r, 1));
      active -= 1;
      return new Response(JSON.stringify({ error: "unknown_document", message: "none" }), {
        status: 404,
      });
    }) as typeof fetch;
    expect(await readRows(createApiClient(BASE, fetchImpl), SB)).toEqual([]);
    expect(peak).toBe(MAX_CONCURRENT);
  });
});
