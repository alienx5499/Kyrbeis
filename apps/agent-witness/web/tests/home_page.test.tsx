// @vitest-environment jsdom
// proves D8.7, D8.8, D8.9, D15.1, D15.2, D6.3
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import Loading from "../src/app/loading.js";
import Page from "../src/app/page.js";
import { HomeView } from "../src/components/home/HomeView.js";
import { ProofSection } from "../src/components/home/ProofSection.js";
import { TamperTeaser } from "../src/components/home/TamperTeaser.js";
import type { ActionDetail } from "../src/lib/detail.js";
import type { HomeData } from "../src/lib/home.js";
import { detailWith, hex } from "./support/fixtures.js";
import { must } from "./support/must.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

// detailWith() has a pending anchor, so the root is not yet called sealed.
const SENTENCE =
  "Your browser rebuilds the path from this action up to the top of the ledger, then checks it against the root of the ledger, which is waiting for a Bitcoin seal. No server is trusted for the answer.";

const filled = (): HomeData => ({
  stats: { sessions: 1, actions: 1, capped: false, lastBlock: null },
  chips: [
    {
      id: "s1",
      startedAt: "2026-01-01T10:00:00Z",
      stoppedAt: null,
      mark: "waiting",
      actionCount: 1,
    },
  ],
  olderIds: [],
  selected: {
    sessionId: "s1",
    actions: [
      {
        id: "a1",
        tool: "write",
        path: "src/a.rs",
        pathKind: "path",
        at: "2026-01-01T10:00:00Z",
        status: "ok",
      },
    ],
    nextOffset: null,
  },
  detail: detailWith(),
});

describe("proof section", () => {
  const html = renderToStaticMarkup(<ProofSection detail={detailWith()} number={3} />);
  it("names the action and says who checks the path", () => {
    // Before the browser check has run, the heading claims nothing.
    expect(html).toContain("Checking action 3.");
    expect(html).not.toContain("holds.");
    expect(html).toContain(SENTENCE);
  });
  it("draws the ProofPath and the AnchorBadge with the seal picture", () => {
    expect(html).toContain("kk-proof");
    expect(html).toContain("kk-anchor");
    expect(html).toContain("/_next/image?url=%2Fwitness%2Fart%2Fseal.webp");
    expect(html).toContain("waiting for a seal");
  });
  it("shows an empty view without a detail", () => {
    const out = renderToStaticMarkup(<ProofSection detail={null} number={null} />);
    expect(out).toContain('role="status"');
    expect(out).not.toContain("holds.");
  });
});

/** A one-step tree built with WebCrypto: root = SHA-256(0x01 || sibling || leaf), leaf at index 1. */
async function provableDetail(over: Partial<ActionDetail> = {}): Promise<ActionDetail> {
  const leaf = hex("d");
  const sibling = hex("f");
  const bytes = (h: string) => Uint8Array.from(must(h.match(/../g)).map((b) => parseInt(b, 16)));
  const data = new Uint8Array(65);
  data[0] = 1;
  data.set(bytes(sibling), 1);
  data.set(bytes(leaf), 33);
  const root = Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", data)), (b) =>
    b.toString(16).padStart(2, "0"),
  ).join("");
  const base = detailWith();
  // No canonical content: the leaf check then rests on the proof alone, as for content-free demos.
  const revision = {
    ...base.revision,
    seq: 1,
    leaf_hash: leaf,
    canonical: undefined,
  } as unknown as ActionDetail["revision"];
  return {
    ...base,
    revision,
    history: [revision],
    digest: { id: "d1", tip_seq: 1, tree_size: 2, root, issued_at: "2026-01-01T11:00:00Z" },
    proof: { leaf_index: 1, tree_size: 2, leaf_hash: leaf, path: [sibling] },
    anchor: { ...must(base.anchor), root },
    ...over,
  };
}

describe("proof section honesty", () => {
  it("proof_heading_matches_verdict", async () => {
    const good = await provableDetail();
    const first = render(<ProofSection detail={good} number={3} />);
    await waitFor(
      () => expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Action 3 holds."),
      // the browser hash check can take over a second on a busy CI runner
      { timeout: 5000 },
    );
    first.unmount();
    // Same proof against a different root: the browser check fails, so the heading must not say "holds".
    const bad = await provableDetail();
    const tampered = {
      ...bad,
      digest: { ...must(bad.digest), root: hex("9") },
      anchor: { ...must(bad.anchor), root: hex("9") },
    };
    const { container } = render(<ProofSection detail={tampered} number={3} />);
    await waitFor(
      () =>
        expect(screen.getByRole("heading", { level: 2 }).textContent).toBe(
          "Action 3 does not match.",
        ),
      // the browser hash check can take over a second on a busy CI runner
      { timeout: 5000 },
    );
    expect(container.textContent).toContain("Tamper alarm");
    expect(container.textContent).not.toContain("holds.");
  });

  it("pending_anchor_not_called_sealed", async () => {
    const pending = render(<ProofSection detail={await provableDetail()} number={3} />);
    expect(pending.container.textContent).toContain("waiting for a Bitcoin seal");
    expect(pending.container.textContent).not.toContain("sealed in Bitcoin");
    pending.unmount();
    const base = await provableDetail();
    const confirmed = {
      ...must(base.anchor),
      state: "confirmed",
      bitcoin_height: 900000,
      bitcoin_block_hash: hex("a"),
      proof_hex: "00",
    };
    const done = render(
      <ProofSection detail={{ ...base, anchor: confirmed as ActionDetail["anchor"] }} number={3} />,
    );
    expect(done.container.textContent).toContain("sealed in Bitcoin");
    expect(done.container.textContent).not.toContain("waiting for a Bitcoin seal");
  });
});

describe("tamper teaser", () => {
  const html = renderToStaticMarkup(<TamperTeaser />);
  it("carries the section 3 copy", () => {
    expect(html).toContain("Try to rewrite history.");
    expect(html).toContain(
      "Be the database admin. Change one row on a sandbox copy, straight in Postgres, the way a real insider would.",
    );
    expect(html).toContain(
      "The record shows the scar at the exact line you changed, and every proof above it fails.",
    );
  });
  it("shows the tamper Plate and a sample scar with a struck old value", () => {
    expect(html).toContain("kk-plate");
    expect(html).toContain("%2Fwitness%2Fart%2Ftamper.webp");
    expect(html).toContain("kk-scar");
    expect(html).toContain("kk-mark-tampered");
    expect(html).toContain("hash no longer fits");
  });
  it("links the danger button to /dba", () => {
    expect(html).toMatch(
      /<a [^>]*href="\/witness\/dba"[^>]*class="kk-btn kk-btn-danger"|<a [^>]*class="kk-btn kk-btn-danger"[^>]*href="\/witness\/dba"/,
    );
    expect(html).toContain("Be the DBA");
  });
  it("uses no inline style and no em dash", () => {
    expect(html.replace(/<img[^>]*>/g, "")).not.toContain("style=");
    expect(html).not.toContain("\u2014");
  });
});

describe("home view", () => {
  it("shows hero, record, proof and teaser in order inside the 1080 px page", () => {
    const out = renderToStaticMarkup(<HomeView data={filled()} />);
    const at = (s: string) => out.indexOf(s);
    expect(out).toContain("kk-home");
    expect(at("carved in stone")).toBeGreaterThan(-1);
    expect(at("The record")).toBeGreaterThan(at("carved in stone"));
    expect(at("Checking action 1.")).toBeGreaterThan(at("The record"));
    expect(at("Try to rewrite history.")).toBeGreaterThan(at("Checking action 1."));
    expect(out).toContain('href="/witness/api/action?id=a1"');
    expect(out).toContain("download=");
    expect(out.replace(/<img[^>]*>/g, "")).not.toContain("style=");
    expect(out).not.toContain("\u2014");
  });
  it("shows the empty view and still offers the teaser when there are no sessions", () => {
    const data: HomeData = {
      ...filled(),
      chips: [],
      selected: null,
      detail: null,
      stats: { sessions: 0, actions: 0, capped: false, lastBlock: null },
    };
    const out = renderToStaticMarkup(<HomeView data={data} />);
    expect(out).toContain("No sessions have been recorded yet.");
    expect(out).toContain('role="status"');
    expect(out).toContain("Try to rewrite history.");
    expect(out).not.toContain("holds.");
  });
});

describe("home page states", () => {
  it("loading uses the Kit loading view", () => {
    const out = renderToStaticMarkup(<Loading />);
    expect(out).toContain('role="status"');
    expect(out).toContain("kk-state");
  });
  it("an API error shows the Kit error view", async () => {
    vi.stubEnv("KYRBEIS_API_URL", "https://api.example.test");
    vi.stubEnv("AGENT_WITNESS_LEDGER_ID", "witness");
    vi.stubGlobal(
      "fetch",
      async () =>
        new Response(JSON.stringify({ error: "internal", message: "ledger is down" }), {
          status: 500,
        }),
    );
    const out = renderToStaticMarkup(await Page());
    expect(out).toContain('role="alert"');
    expect(out).toContain("ledger is down");
  });
  it("an empty ledger shows the empty view", async () => {
    vi.stubEnv("KYRBEIS_API_URL", "https://api.example.test");
    vi.stubEnv("AGENT_WITNESS_LEDGER_ID", "witness");
    vi.stubGlobal(
      "fetch",
      async () =>
        new Response(JSON.stringify({ error: "unknown_document", message: "none" }), {
          status: 404,
        }),
    );
    const out = renderToStaticMarkup(await Page());
    expect(out).toContain("No sessions have been recorded yet.");
  });
});
