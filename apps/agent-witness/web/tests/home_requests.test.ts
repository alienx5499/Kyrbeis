// proves D9.1, D9.2, D9.3, D9.4, D9.5, D8.2, D8.4
// Request-count tests for the Home loaders. No network: a counting fake fetch
// builds every document from the URL, so 10,000 actions need no table.

import { createApiClient } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";
import { loadActionPage } from "../src/lib/actions.js";
import { loadHome } from "../src/lib/home.js";
import { ACTION_PAGE_SIZE } from "../src/lib/limit.js";
import { loadOlderSessions } from "../src/lib/sessions.js";

const BASE = "https://api.example.test";
const L = "witness";
const INDEX = "00000000-0000-0000-0000-000000000001";
const SESSIONS = Array.from({ length: 12 }, (_, i) => `s${String(i + 1).padStart(2, "0")}`);
const NEWEST = "s12";

const hex = (c: string) => c.repeat(64);
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status });
const missing = (error: string) => json({ error, message: "none" }, 404);

/** Action ids of a session: `<sid>-a<n>`; the newest session has `newestCount`. */
function actionIds(sid: string, newestCount: number): string[] {
  const n = sid === NEWEST ? newestCount : 2;
  return Array.from({ length: n }, (_, i) => `${sid}-a${i}`);
}

function fakeLedger(newestCount: number) {
  const urls: string[] = [];
  const fetchImpl = (async (input: unknown) => {
    const url = String(input);
    urls.push(url);
    const path = url.slice(BASE.length);
    let m: RegExpMatchArray | null;
    if (path === `/ledgers/${L}/documents/sessions/${INDEX}`) {
      return json({ seq: 0, canonical: { data: { sessions: SESSIONS } } });
    }
    m = path.match(/^\/ledgers\/witness\/documents\/sessions\/(s\d+)$/);
    if (m) {
      const sid = m[1] ?? "";
      const seq = SESSIONS.indexOf(sid) + 1;
      return json({
        seq,
        canonical: {
          data: {
            state: "stopped",
            started_at: "2026-01-01T10:00:00Z",
            stopped_at: "2026-01-01T10:05:00Z",
            actions: actionIds(sid, newestCount),
          },
        },
      });
    }
    m = path.match(/^\/ledgers\/witness\/documents\/actions\/([^/]+)\/history$/);
    if (m) {
      return json([{ seq: 100, version: 1, canonical: { data: {} } }]);
    }
    m = path.match(/^\/ledgers\/witness\/documents\/actions\/([^/]+)$/);
    if (m) {
      return json({
        seq: 100,
        canonical: {
          data: {
            tool: "fsWrite",
            path: "src/a.rs",
            at: "2026-01-01T10:01:00Z",
            status: "recorded",
          },
        },
      });
    }
    if (path === `/ledgers/${L}/digests`) {
      const digests = SESSIONS.map((_, i) => ({
        id: `d${i + 1}`,
        tip_seq: i + 1,
        tree_size: i + 1,
        root: hex("a"),
        issued_at: "2026-01-01T00:00:00Z",
      }));
      digests.push({ id: "d99", tip_seq: 1000, tree_size: 1000, root: hex("b"), issued_at: "x" });
      return json(digests);
    }
    if (path.startsWith(`/ledgers/${L}/proofs/inclusion`)) {
      return json({ leaf_index: 99, tree_size: 1000, leaf_hash: hex("c"), path: [] });
    }
    m = path.match(/^\/ledgers\/witness\/anchors\/d(\d+)$/);
    if (m) {
      const k = Number(m[1]);
      if (k % 2 === 1 && k !== 99) return missing("unknown_anchor");
      return json({
        digest_id: `d${k}`,
        state: "confirmed",
        bitcoin_height: 800000 + k,
        bitcoin_block_hash: hex("d"),
        proof_hex: "00",
      });
    }
    return missing("unknown_document");
  }) as typeof fetch;
  return { client: createApiClient(BASE, fetchImpl), urls };
}

describe("home_request_count_fixed", () => {
  for (const count of [10, 10_000]) {
    it(`makes a fixed number of requests with ${count} actions in the newest session`, async () => {
      const { client, urls } = fakeLedger(count);
      const home = await loadHome(client, L);
      // index 1 + sessions 10 + digests 1 + anchors 10 + actions min(20, n) + history, proof, anchor 3
      expect(urls).toHaveLength(25 + Math.min(ACTION_PAGE_SIZE, count));
      expect(urls.filter((u) => u.endsWith("/digests"))).toHaveLength(1);
      expect(home.stats.sessions).toBe(12);
      expect(home.stats.actions).toBe(9 * 2 + count);
      expect(home.stats.capped).toBe(true);
      expect(home.selected?.actions).toHaveLength(Math.min(ACTION_PAGE_SIZE, count));
      expect(home.selected?.nextOffset).toBe(count > ACTION_PAGE_SIZE ? ACTION_PAGE_SIZE : null);
      expect(home.detail).not.toBeNull();
      expect(home.stats.lastBlock).toBe(800012);
    });
  }

  it("loads the first page and the first action's detail in parallel", async () => {
    const { client, urls } = fakeLedger(100);
    await loadHome(client, L);
    const history = urls.findIndex((u) => u.endsWith("/history"));
    const actionReads = urls.flatMap((u, i) => (/\/documents\/actions\/[^/]+$/.test(u) ? [i] : []));
    const lastAction = Math.max(...actionReads);
    expect(history).toBeGreaterThan(-1);
    expect(history).toBeLessThan(lastAction);
  });
});

describe("home_props_stay_small", () => {
  it("chips carry a count, never the session's action ids", async () => {
    const { client } = fakeLedger(10_000);
    const home = await loadHome(client, L);
    for (const chip of home.chips) {
      expect(Object.keys(chip).sort()).toEqual([
        "actionCount",
        "id",
        "mark",
        "startedAt",
        "stoppedAt",
      ]);
    }
    expect(home.chips.find((c) => c.id === NEWEST)?.actionCount).toBe(10_000);
  });

  it("serialises only the shown actions: no unshown id and a few KB", async () => {
    const { client } = fakeLedger(10_000);
    const text = JSON.stringify(await loadHome(client, L));
    expect(text).toContain(`${NEWEST}-a${ACTION_PAGE_SIZE - 1}"`);
    expect(text).not.toContain(`${NEWEST}-a${ACTION_PAGE_SIZE}"`);
    expect(text).not.toContain("s11-a0");
    expect(text.length).toBeLessThan(12_000);
  });

  it("older sessions from the route carry counts too", async () => {
    const { client } = fakeLedger(10);
    const older = await loadOlderSessions(client, L, ["s01", "s02"]);
    expect(JSON.stringify(older)).not.toContain("-a0");
    expect(older.chips.map((c) => c.actionCount)).toEqual([2, 2]);
  });
});

describe("actions_paged_by_page_size", () => {
  it("reads one document per action, one page at a time, with the next offset", async () => {
    const { client, urls } = fakeLedger(50);
    const ids = actionIds(NEWEST, 50);
    const second = await loadActionPage(client, L, ids, ACTION_PAGE_SIZE);
    expect(urls).toHaveLength(ACTION_PAGE_SIZE);
    expect(second.actions.map((a) => a.id)).toEqual(ids.slice(20, 40));
    expect(second.nextOffset).toBe(40);
    const last = await loadActionPage(client, L, ids, 40);
    expect(last.actions).toHaveLength(10);
    expect(last.nextOffset).toBeNull();
    expect(second.actions[0]).toMatchObject({
      tool: "fsWrite",
      pathKind: "path",
      path: "src/a.rs",
    });
  });
});

describe("sessions_capped_at_ten_with_show_older", () => {
  it("takes the index tail, newest first, and keeps the rest as older ids", async () => {
    const { client } = fakeLedger(10);
    const home = await loadHome(client, L);
    expect(home.chips.map((c) => c.id)).toEqual(SESSIONS.slice(2).reverse());
    expect(home.olderIds).toEqual(["s01", "s02"]);
    expect(home.selected?.sessionId).toBe(NEWEST);
    expect(home.chips.find((c) => c.id === "s12")?.mark).toBe("sealed");
    expect(home.chips.find((c) => c.id === "s11")?.mark).toBe("waiting");
  });

  it("shows older sessions with at most 21 requests", async () => {
    const { client, urls } = fakeLedger(10);
    const older = await loadOlderSessions(client, L, ["s01", "s02"]);
    expect(urls.length).toBeLessThanOrEqual(21);
    expect(older.chips.map((c) => c.id)).toEqual(["s02", "s01"]);
    expect(older.olderIds).toEqual([]);
  });

  it("an empty ledger gives empty data", async () => {
    const client = createApiClient(BASE, (async () => missing("unknown_document")) as typeof fetch);
    const home = await loadHome(client, L);
    expect(home.chips).toEqual([]);
    expect(home.selected).toBeNull();
    expect(home.detail).toBeNull();
    expect(home.stats).toEqual({ sessions: 0, actions: 0, capped: false, lastBlock: null });
  });
});
