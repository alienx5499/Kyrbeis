// @vitest-environment jsdom
// proves C7.1 (digest list), C7.2 (history), C7.3 (proof and anchor on pick),
// C7.4 (tamper alarm), C7.5 (one failing part leaves the others usable)
// Result text appears twice by design (visible line plus the aria-live announcement, C8.3), so these queries use the All variants.
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { createApiClient } from "../src/api.js";
import type { AnchorJson, DigestJson, RevisionJson } from "../src/api-types.js";
import { JournalExplorer } from "../src/components/JournalExplorer.js";
import { type FakeRoutes, fakeFetch } from "./support/fakeFetch.js";
import { preimage, realCase } from "./support/realTree.js";
import { inclusionProofs } from "./support/vectors.js";

afterEach(cleanup);

const BASE = "http://api.test";
const LEDGER = "demo";
const HASH = "00000000000000000001a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f7";

// Vector: leaf 3 of a 7-leaf tree. Its digest (tree_size 7) is the one the proof verifies against.
const vector = inclusionProofs.find((v) => v.leaf_index === 3 && v.tree_size === 7);
if (vector === undefined) throw new Error("vector 3/7 missing");
const good = await realCase(3, 7); // real preimages, so content binds to the proved leaf
const SEQ = good.revision.seq;

const digestOld: DigestJson = {
  id: "digest-4",
  tip_seq: 3,
  tree_size: 4,
  root: "11".repeat(32),
  issued_at: "2025-03-01T00:00:00Z",
};
const digestGood: DigestJson = {
  id: good.digest.id,
  tip_seq: good.digest.tip_seq,
  tree_size: good.digest.tree_size,
  root: good.digest.root,
  issued_at: "2025-03-02T00:00:00Z",
};
// Newest overall, but its tree_size (3) does not exceed seq 3, so it cannot cover the revision.
const digestTooSmall: DigestJson = {
  id: "digest-3",
  tip_seq: 2,
  tree_size: 3,
  root: "22".repeat(32),
  issued_at: "2025-03-03T00:00:00Z",
};

function rev(version: number, seq: number, leaf_hash: string, superseded: boolean): RevisionJson {
  return {
    seq,
    table: "invoices",
    document_id: "doc-1",
    version,
    deleted: false,
    superseded,
    leaf_hash,
    canonical: preimage(seq, version) as unknown as RevisionJson["canonical"],
  };
}
const revisions = [
  rev(1, SEQ, good.revision.leaf_hash, true),
  rev(2, 5, await good.leafOf(5, 2), false),
];

const confirmed: AnchorJson = {
  digest_id: digestGood.id,
  ledger: LEDGER,
  root: digestGood.root,
  version: 1,
  attempts: 1,
  requested_at: 1_700_000_000,
  submitted_at: 1_700_000_100,
  state: "confirmed",
  bitcoin_height: 850_123,
  bitcoin_block_hash: HASH,
  proof_hex: "00",
};

const L = `${BASE}/ledgers/${LEDGER}`;
const URL_DIGESTS = `${L}/digests`;
const URL_HISTORY = `${L}/documents/invoices/doc-1/history`;
const URL_INCLUSION = `${L}/proofs/inclusion?seq=${SEQ}&digest=${digestGood.id}`;
const URL_ANCHOR = `${L}/anchors/${digestGood.id}`;
const URL_VERIFY = `${L}/verify`;

function routes(over: FakeRoutes = {}): FakeRoutes {
  return {
    [URL_DIGESTS]: { body: [digestOld, digestGood, digestTooSmall] },
    [URL_HISTORY]: { body: revisions },
    [URL_INCLUSION]: { body: good.proof },
    [URL_ANCHOR]: { body: confirmed },
    [URL_VERIFY]: {
      body: { findings: [], incomplete: [], truncated: false, clean: true, complete: true },
    },
    ...over,
  };
}

function setup(over: FakeRoutes = {}) {
  const fake = fakeFetch(routes(over));
  const client = createApiClient(BASE, fake.fetch);
  const view = render(<JournalExplorer client={client} ledger={LEDGER} />);
  return { ...view, calls: fake.calls };
}

async function openDocument(): Promise<void> {
  fireEvent.change(screen.getByLabelText(/^table$/i), { target: { value: "invoices" } });
  fireEvent.change(screen.getByLabelText(/document id/i), { target: { value: "doc-1" } });
  const form = screen.getByLabelText(/^table$/i).closest("form");
  if (form === null) throw new Error("table input is not in a form");
  fireEvent.submit(form);
  await screen.findByText(/actor-1/);
}

async function pickRevisionOne(): Promise<void> {
  const row = screen.getByText(/actor-1/).closest("li");
  const button = row?.querySelector("button");
  if (button == null) throw new Error("no revision button");
  fireEvent.click(button);
}

function urls(calls: { url: string }[]): string[] {
  return calls.map((c) => c.url);
}

describe("JournalExplorer digest list (C7.1)", () => {
  it("lists each digest with tip_seq, tree_size, issue time and root in hex", async () => {
    const { container } = setup();
    await waitFor(() => expect(container.textContent).toContain(digestGood.root));
    const text = container.textContent ?? "";
    for (const d of [digestOld, digestGood, digestTooSmall]) {
      expect(text).toContain(d.root);
      expect(text).toContain(String(d.tip_seq));
      expect(text).toContain(String(d.tree_size));
      const time = Array.from(container.querySelectorAll("time")).some(
        (t) => t.getAttribute("datetime") === d.issued_at,
      );
      expect(text.includes(d.issued_at) || time).toBe(true);
    }
  });

  it("calls the digests route for the given ledger", async () => {
    const { container, calls } = setup();
    await waitFor(() => expect(container.textContent).toContain(digestGood.root));
    expect(urls(calls)).toContain(URL_DIGESTS);
  });
});

describe("JournalExplorer document history (C7.2)", () => {
  it("has labelled native inputs for table and document id", () => {
    setup();
    expect(screen.getByLabelText(/^table$/i).tagName).toBe("INPUT");
    expect(screen.getByLabelText(/document id/i).tagName).toBe("INPUT");
  });

  it("shows RevisionHistory from the history route after entering table and id", async () => {
    const { container, calls } = setup();
    await openDocument();
    expect(urls(calls)).toContain(URL_HISTORY);
    const rows = container.querySelectorAll("li.ghost, li.current");
    expect(rows).toHaveLength(2);
    expect(container.querySelector("li.current")?.textContent).toContain("actor-2");
  });
});

describe("JournalExplorer proof and anchor on pick (C7.3)", () => {
  it("fetches the inclusion proof then the anchor and shows both results", async () => {
    const { calls } = setup();
    await openDocument();
    await pickRevisionOne();
    expect((await screen.findAllByText(/Verified in your browser/)).length).toBeGreaterThan(0);
    expect((await screen.findAllByText(/Confirmed at block 850123/)).length).toBeGreaterThan(0);
    const seen = urls(calls);
    expect(seen).toContain(URL_INCLUSION);
    expect(seen).toContain(URL_ANCHOR);
    expect(seen.indexOf(URL_INCLUSION)).toBeLessThan(seen.indexOf(URL_ANCHOR));
  });

  it("defaults to the newest digest whose tree_size exceeds seq", async () => {
    const { calls } = setup();
    await openDocument();
    await pickRevisionOne();
    await screen.findAllByText(/Verified in your browser/);
    const inclusion = urls(calls).filter((u) => u.includes("/proofs/inclusion"));
    expect(inclusion).toEqual([URL_INCLUSION]);
  });

  it("uses a different digest when the labelled select is changed", async () => {
    const { calls } = setup();
    await openDocument();
    const select = await screen.findByRole("combobox", { name: /digest/i });
    expect(select.tagName).toBe("SELECT");
    expect((select as HTMLSelectElement).value).toBe(digestGood.id);
    fireEvent.change(select, { target: { value: digestOld.id } });
    await pickRevisionOne();
    const expected = `${L}/proofs/inclusion?seq=${SEQ}&digest=${digestOld.id}`;
    await waitFor(() => expect(urls(calls)).toContain(expected));
    expect(urls(calls)).not.toContain(URL_INCLUSION);
  });
});

describe("JournalExplorer tamper alarm (C7.4)", () => {
  it("shows the TamperAlarm from the verify route", async () => {
    const { calls } = setup();
    expect((await screen.findAllByText(/History matches/)).length).toBeGreaterThan(0);
    expect(urls(calls)).toContain(URL_VERIFY);
  });

  it("shows findings from the verify route", async () => {
    setup({
      [URL_VERIFY]: {
        body: {
          findings: [{ kind: "revision_missing", seq: 8123 }],
          incomplete: [],
          truncated: false,
          clean: false,
          complete: true,
        },
      },
    });
    expect((await screen.findAllByText(/8123/)).length).toBeGreaterThan(0);
    expect(document.body.textContent).not.toContain("History matches");
  });
});

describe("JournalExplorer one failing route (C7.5)", () => {
  const apiError = (message: string) => ({ status: 500, body: { error: "internal", message } });

  it("shows the anchor error and keeps the proof, history and alarm usable", async () => {
    const { container } = setup({ [URL_ANCHOR]: apiError("anchor store down") });
    await openDocument();
    await pickRevisionOne();
    expect((await screen.findAllByText(/Verified in your browser/)).length).toBeGreaterThan(0);
    const alerts = container.querySelectorAll('[role="alert"]');
    expect(alerts).toHaveLength(1);
    expect(alerts[0]?.textContent).toContain("internal");
    expect(alerts[0]?.textContent).toContain("anchor store down");
    expect(document.body.textContent).not.toContain("Confirmed at block");
    expect(screen.getAllByText(/History matches/).length).toBeGreaterThan(0);
    expect(screen.getByText(/actor-2/)).toBeTruthy();
    // still usable: another revision can be picked
    fireEvent.click(
      screen
        .getByText(/actor-2/)
        .closest("li")!
        .querySelector("button")!,
    );
    expect(container.querySelector("li.current")).not.toBeNull();
  });

  it("shows the verify error and keeps the digests and history usable", async () => {
    const { container } = setup({ [URL_VERIFY]: apiError("verify unavailable") });
    await waitFor(() => expect(container.textContent).toContain("verify unavailable"));
    expect(container.textContent).toContain(digestGood.root);
    expect(document.body.textContent).not.toContain("History matches");
    await openDocument();
    await pickRevisionOne();
    expect((await screen.findAllByText(/Verified in your browser/)).length).toBeGreaterThan(0);
  });

  it("shows the history error inside the history part only", async () => {
    const { container } = setup({
      [URL_HISTORY]: { status: 404, body: { error: "not_found", message: "no such document" } },
    });
    fireEvent.change(screen.getByLabelText(/^table$/i), { target: { value: "invoices" } });
    fireEvent.change(screen.getByLabelText(/document id/i), { target: { value: "doc-1" } });
    fireEvent.submit(screen.getByLabelText(/^table$/i).closest("form")!);
    await waitFor(() => expect(container.textContent).toContain("no such document"));
    expect(screen.getAllByText(/History matches/).length).toBeGreaterThan(0);
    expect(container.textContent).toContain(digestGood.root);
  });
});

describe("JournalExplorer look (D6.1)", () => {
  it("renders in both themes with no inline style and sketch form controls", () => {
    for (const theme of ["light", "dark"] as const) {
      const fake = fakeFetch(routes());
      const client = createApiClient(BASE, fake.fetch);
      const { container, unmount } = render(
        <JournalExplorer client={client} ledger={LEDGER} theme={theme} />,
      );
      expect(container.querySelector(`[data-theme="${theme}"]`)).not.toBeNull();
      expect(container.querySelector("[style]")).toBeNull();
      expect(container.querySelector("form button.kk-btn")).not.toBeNull();
      expect(container.querySelectorAll("input.kk-input").length).toBe(2);
      unmount();
    }
  });
});
