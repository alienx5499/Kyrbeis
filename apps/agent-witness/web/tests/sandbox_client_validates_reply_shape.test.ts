// proves H15.9
import { ApiError } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";
import { getSandbox, postSandbox } from "../src/lib/sandbox/client.js";

const RAW = "internal stack trace at db-7.example";

function reply(status: number, body: unknown): typeof fetch {
  return (async () => new Response(JSON.stringify(body), { status })) as typeof fetch;
}

async function failure(run: () => Promise<unknown>): Promise<ApiError> {
  try {
    await run();
  } catch (e) {
    expect(e).toBeInstanceOf(ApiError);
    return e as ApiError;
  }
  throw new Error("expected a refusal");
}

const clean = { findings: [], incomplete: [], truncated: false, clean: true, complete: true };
const row = {
  table: "payments",
  documentId: "d1",
  version: 1,
  seq: 1,
  party: "p",
  amount: "100",
  transaction: "T1",
  date: "2024-04-01",
};
const { transaction: _t, ...noTransaction } = row;
const { date: _d, ...noDate } = row;

describe("sandbox_client_validates_reply_shape", () => {
  it("accepts a well-formed view", async () => {
    const view = { rows: [row], report: clean, proofs: [] };
    expect(await getSandbox("x", reply(200, view))).toEqual(view);
  });

  const malformed: Array<[string, unknown]> = [
    ["an empty object", {}],
    ["rows that are not an array", { rows: "x", report: clean, proofs: [] }],
    ["a missing report", { rows: [], proofs: [] }],
    ["a report without findings", { rows: [], report: { clean: true }, proofs: [] }],
    ["proofs that are not an array", { rows: [], report: clean, proofs: {} }],
    ["a row of the wrong shape", { rows: [{ table: 1 }], report: clean, proofs: [] }],
    ["an array instead of an object", []],
    ["a row without its transaction", { rows: [noTransaction], report: clean, proofs: [] }],
    ["a row without its date", { rows: [noDate], report: clean, proofs: [] }],
    [
      "a row with a numeric date",
      { rows: [{ ...row, date: 20240401 }], report: clean, proofs: [] },
    ],
  ];
  for (const [name, body] of malformed) {
    it(`refuses ${name} instead of casting`, async () => {
      const e = await failure(() => getSandbox("x", reply(200, body)));
      expect(e.code).toBe("network");
    });
  }

  it("keeps raw server text out of the error of a refused view", async () => {
    const e = await failure(() => getSandbox("x", reply(500, { error: RAW })));
    expect(e.message).not.toContain(RAW);
  });

  it("keeps raw server text out of the error of a refused create", async () => {
    for (const status of [429, 503, 500]) {
      const e = await failure(() => postSandbox(reply(status, { error: RAW })));
      expect(e.message).not.toContain(RAW);
    }
  });

  it("names the refusal from the route's error code, with a handwritten line", async () => {
    const limited = await failure(() =>
      postSandbox(reply(429, { error: "sandbox_rate_limited", message: RAW })),
    );
    expect(limited.code).toBe("sandbox_rate_limited");
    expect(limited.message).toMatch(/You've made a lot/);
    const odd = await failure(() => postSandbox(reply(502, { error: "weird", message: RAW })));
    expect(odd.code).toBe("network");
  });

  it("refuses a create reply without a string id", async () => {
    const e = await failure(() => postSandbox(reply(200, { id: 7 })));
    expect(e.code).toBe("network");
  });
});
