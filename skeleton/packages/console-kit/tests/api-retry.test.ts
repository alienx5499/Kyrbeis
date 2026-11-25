import { describe, expect, it } from "vitest";
import { ApiError, createApiClient, FIXED_ERROR } from "../src/api.js";

const BASE = "https://api.example.test";

type Step = "down" | "hang" | { status: number; text: string; retryAfter?: string };

const json = (status: number, body: unknown) => ({ status, text: JSON.stringify(body) });

/** Replays one step per call; the last step repeats. "hang" waits until the signal aborts. */
function scripted(steps: Step[]) {
  let calls = 0;
  const impl = async (_input: RequestInfo | URL, init?: RequestInit): Promise<Response> => {
    const step = steps[Math.min(calls, steps.length - 1)];
    calls += 1;
    if (step === "down") throw new TypeError("network down");
    if (step === "hang") {
      return new Promise((_, reject) => {
        init?.signal?.addEventListener("abort", () => reject(init.signal?.reason));
      });
    }
    const headers = step?.retryAfter === undefined ? undefined : { "retry-after": step.retryAfter };
    return new Response(step?.text, { status: step?.status, headers });
  };
  return { fetch: impl as typeof fetch, calls: () => calls };
}

function client(steps: Step[], timeoutMs = 8000) {
  const fake = scripted(steps);
  const waits: number[] = [];
  const api = createApiClient(BASE, fake.fetch, {
    sleep: async (ms) => {
      waits.push(ms);
    },
    random: () => 0.5,
    timeoutMs,
  });
  return { api, waits, calls: fake.calls };
}

describe("api client retry", () => {
  it("succeeds after two network failures, with three fetch calls", async () => {
    const t = client(["down", "down", json(200, { status: "ok" })]);
    expect(await t.api.health()).toEqual({ status: "ok" });
    expect(t.calls()).toBe(3);
  });

  it("waits about 300ms then about 900ms between attempts", async () => {
    const t = client(["down"]);
    await expect(t.api.health()).rejects.toBe(FIXED_ERROR);
    expect(t.waits).toEqual([300, 900]);
  });

  it("keeps jitter within 20 percent", async () => {
    const fake = scripted(["down"]);
    const waits: number[] = [];
    const sleep = async (ms: number) => {
      waits.push(ms);
    };
    await createApiClient(BASE, fake.fetch, { sleep, random: () => 0 })
      .health()
      .catch(() => {});
    await createApiClient(BASE, fake.fetch, { sleep, random: () => 0.999999 })
      .health()
      .catch(() => {});
    expect(waits).toEqual([240, 720, 360, 1080]);
  });

  it("gives the final JSON error after three 503 replies", async () => {
    const t = client([json(503, { error: "unavailable", message: "Busy." })]);
    const err = await t.api.health().catch((e: unknown) => e);
    expect(err).toEqual(new ApiError("unavailable", "Busy."));
    expect(t.calls()).toBe(3);
  });

  it("gives FIXED_ERROR after three non-JSON 502 replies", async () => {
    const t = client([{ status: 502, text: "<html>Bad gateway</html>" }]);
    await expect(t.api.health()).rejects.toBe(FIXED_ERROR);
    expect(t.calls()).toBe(3);
  });

  it.each([504, 429])("retries HTTP %i", async (status) => {
    const t = client([json(status, {}), json(200, { status: "ok" })]);
    expect(await t.api.health()).toEqual({ status: "ok" });
    expect(t.calls()).toBe(2);
  });

  it("returns a 404 JSON error at once, with one call", async () => {
    const t = client([json(404, { error: "not_found", message: "No such ledger." })]);
    const err = await t.api.health().catch((e: unknown) => e);
    expect(err).toEqual(new ApiError("not_found", "No such ledger."));
    expect(t.calls()).toBe(1);
    expect(t.waits).toEqual([]);
  });

  it("does not retry a 500 or a 200 with a non-JSON body", async () => {
    const a = client([json(500, { error: "boom", message: "Broke." })]);
    await expect(a.api.health()).rejects.toEqual(new ApiError("boom", "Broke."));
    expect(a.calls()).toBe(1);
    const b = client([{ status: 200, text: "nope" }]);
    await expect(b.api.health()).rejects.toBe(FIXED_ERROR);
    expect(b.calls()).toBe(1);
  });

  it("times out a hanging attempt and retries it", async () => {
    const t = client(["hang", "hang", json(200, { status: "ok" })], 5);
    expect(await t.api.health()).toEqual({ status: "ok" });
    expect(t.calls()).toBe(3);
  });

  it("gives FIXED_ERROR when every attempt times out", async () => {
    const t = client(["hang"], 5);
    await expect(t.api.health()).rejects.toBe(FIXED_ERROR);
    expect(t.calls()).toBe(3);
  });

  it("honours Retry-After on 429 and 503, capped at 2s", async () => {
    const t = client([
      { status: 429, text: "{}", retryAfter: "1" },
      { status: 503, text: "{}", retryAfter: "120" },
      json(200, { status: "ok" }),
    ]);
    await t.api.health();
    expect(t.waits).toEqual([1000, 2000]);
  });

  it("ignores an unreadable Retry-After and uses the backoff", async () => {
    const t = client([{ status: 503, text: "{}", retryAfter: "soon" }, json(200, {})]);
    await t.api.health();
    expect(t.waits).toEqual([300]);
  });

  it("sends a timeout signal with each attempt", async () => {
    const seen: RequestInit[] = [];
    const fetchImpl = (async (_u: RequestInfo | URL, init?: RequestInit) => {
      seen.push(init ?? {});
      return new Response("{}");
    }) as typeof fetch;
    await createApiClient(BASE, fetchImpl).health();
    expect(seen[0]?.method).toBe("GET");
    expect(seen[0]?.signal).toBeInstanceOf(AbortSignal);
  });
});
