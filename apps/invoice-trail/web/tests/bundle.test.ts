import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import {
  type AnchorJson,
  type DigestJson,
  type InclusionJson,
  type RevisionJson,
  smallestCovering,
} from "@kyrbeis/console-kit";
import { verifyBundle } from "@kyrbeis/invoice-trail-verifier/check";
import { describe, expect, it } from "vitest";
import { assembleBundle } from "../src/lib/bundle.js";
import { createClient } from "../src/lib/client.js";
import { IN_FLIGHT, mapLimit } from "../src/lib/covering.js";

// Real Rust API replies written by kyrbeis-api/tests/web_fixtures.rs.
const DIR = fileURLToPath(new URL("../../../../skeleton/fixtures/api/", import.meta.url));

function fixture<T>(name: string): T {
  return JSON.parse(readFileSync(`${DIR}${name}.json`, "utf8")) as T;
}

/** A fetch that answers the four bundle GETs from the committed fixtures. */
function fixtureFetch(): typeof fetch {
  const history = fixture<RevisionJson[]>("history");
  const digests = fixture<DigestJson[]>("digests");
  const anchor = fixture<AnchorJson>("anchor");
  return (async (url: string) => {
    const u = new URL(url);
    let body: unknown;
    if (u.pathname.endsWith("/history")) body = history;
    else if (u.pathname.endsWith("/digests")) body = digests;
    else if (u.pathname.includes("/anchors/")) body = anchor;
    else if (u.pathname.endsWith("/proofs/inclusion")) {
      const seq = u.searchParams.get("seq");
      body = fixture<InclusionJson>(`inclusion_seq${seq}`);
    } else return new Response("{}", { status: 404 });
    return new Response(JSON.stringify(body), { status: 200 });
  }) as unknown as typeof fetch;
}

async function assembleFromFixtures() {
  const client = createClient("http://api.example", fixtureFetch());
  const ledgerId = fixture<{ id: string }>("ledger").id;
  const history = fixture<RevisionJson[]>("history");
  const documentId = (history[0] as RevisionJson).document_id;
  const digests = await client.digests(ledgerId);
  const newest = history[history.length - 1] as RevisionJson;
  const digest = smallestCovering(digests, newest.seq);
  if (digest === undefined) throw new Error("no covering digest");
  const inclusions = await mapLimit(history, IN_FLIGHT, (r) =>
    client.inclusionProof(ledgerId, r.seq, digest.id),
  );
  const anchor = await client.anchor(ledgerId, digest.id);
  return assembleBundle({
    documentId,
    history: await client.history(ledgerId, "invoices", documentId),
    inclusions,
    digest,
    anchor,
  });
}

describe("bundle verifies offline", () => {
  // proves H11.3
  it("web_bundle_verifies_offline", async () => {
    const bundle = await assembleFromFixtures();
    expect(bundle.revisions.length).toBeGreaterThanOrEqual(2);
    const result = await verifyBundle(bundle);
    expect(result.bundleErrors).toEqual([]);
    expect(result.ok).toBe(true);

    // Mutation: one revision's canonical data changes; the check must fail.
    const tampered = structuredClone(bundle);
    const canonical = (tampered.revisions[0] as { canonical: Record<string, unknown> }).canonical;
    (canonical.data as Record<string, unknown>).total_paisa = "1";
    const bad = await verifyBundle(tampered);
    expect(bad.ok).toBe(false);
    expect(bad.revisions[0]?.status).toBe("failed");
  });
});

describe("bundle route limiter", () => {
  // proves H11.4
  it("limiter_caps_in_flight_at_8", async () => {
    let running = 0;
    let max = 0;
    const items = Array.from({ length: 40 }, (_, i) => i);
    const out = await mapLimit(items, IN_FLIGHT, async (n) => {
      running += 1;
      max = Math.max(max, running);
      await new Promise((r) => setTimeout(r, 2));
      running -= 1;
      return n * 2;
    });
    expect(IN_FLIGHT).toBe(8);
    expect(max).toBe(8);
    expect(out).toEqual(items.map((n) => n * 2));
  });
});
