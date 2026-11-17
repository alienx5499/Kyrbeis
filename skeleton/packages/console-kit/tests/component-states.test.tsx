// @vitest-environment jsdom
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import type { ReactElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { type ApiError, createApiClient } from "../src/api.js";
import type { AnchorJson, DigestJson, ReportJson, RevisionJson } from "../src/api-types.js";
import { AnchorBadge } from "../src/components/AnchorBadge.js";
import { JournalExplorer } from "../src/components/JournalExplorer.js";
import { ProofPath } from "../src/components/ProofPath.js";
import { RevisionHistory } from "../src/components/RevisionHistory.js";
import { TamperAlarm } from "../src/components/TamperAlarm.js";
import { fakeFetch } from "./support/fakeFetch.js";
import {
  expectAccessibleNames,
  expectCodeAndMessageOnly,
  expectTabReachable,
  FOCUSABLE,
  leakyError,
} from "./support/states.js";
import { inclusionCase, inclusionProofs } from "./support/vectors.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

// ---- Task 10.1: all five Components render empty, loading and error states ----
// proves C8.1 (three states), C8.2 (keyboard reach, accessible names), C8.6 (error shows code and message only), C13.8

const vector = inclusionProofs.find((v) => v.leaf_index === 3 && v.tree_size === 7);
if (vector === undefined) throw new Error("vector 3/7 missing");
const good = inclusionCase(vector);
const HASH = "00000000000000000001a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f7";

const revision: RevisionJson = {
  seq: good.revision.seq,
  table: "invoices",
  document_id: "doc-1",
  version: 1,
  deleted: false,
  superseded: false,
  leaf_hash: good.revision.leaf_hash,
  canonical: { meta: { actor: "actor-1", reason: null, at: "2025-02-01T10:00:00Z" } },
};
const anchor: AnchorJson = {
  digest_id: good.digest.id,
  ledger: "demo",
  root: good.digest.root,
  version: 1,
  attempts: 1,
  requested_at: 1_700_000_000,
  submitted_at: 1_700_000_100,
  state: "confirmed",
  bitcoin_height: 850_123,
  bitcoin_block_hash: HASH,
  proof_hex: "00",
};
const report: ReportJson = {
  findings: [{ kind: "revision_missing", seq: 8123 }],
  incomplete: [],
  truncated: false,
  clean: false,
  complete: true,
};
const digest: DigestJson = { ...good.digest, issued_at: "2025-03-02T00:00:00Z" };

describe("Components empty, loading and error states", () => {
  const cases: Array<{
    name: string;
    empty: () => ReactElement;
    emptyText: RegExp;
    loading: () => ReactElement;
    error: (e: ApiError) => ReactElement;
  }> = [
    {
      name: "RevisionHistory",
      empty: () => <RevisionHistory revisions={[]} />,
      emptyText: /No revisions yet/,
      loading: () => <RevisionHistory loading />,
      error: (e) => <RevisionHistory error={e} />,
    },
    {
      name: "ProofPath",
      empty: () => <ProofPath />,
      emptyText: /No proof to check/,
      loading: () => <ProofPath loading />,
      error: (e) => <ProofPath error={e} />,
    },
    {
      name: "AnchorBadge",
      empty: () => <AnchorBadge />,
      emptyText: /No anchor yet/,
      loading: () => <AnchorBadge loading />,
      error: (e) => <AnchorBadge error={e} />,
    },
    {
      name: "TamperAlarm",
      empty: () => <TamperAlarm />,
      emptyText: /No verification result yet/,
      loading: () => <TamperAlarm loading />,
      error: (e) => <TamperAlarm error={e} />,
    },
  ];

  for (const c of cases) {
    it(`${c.name} renders an empty state with role status`, () => {
      render(c.empty());
      expect(screen.getByRole("status").textContent).toMatch(c.emptyText);
      expect(screen.queryByRole("alert")).toBeNull();
    });

    it(`${c.name} renders a loading state with role status`, () => {
      render(c.loading());
      const status = screen.getByRole("status");
      expect(status.textContent).toMatch(/\S/);
      expect(screen.queryByRole("alert")).toBeNull();
    });

    it(`${c.name} renders an error with code and message only`, () => {
      const { container } = render(c.error(leakyError()));
      expectCodeAndMessageOnly(container);
    });

    it(`${c.name} error wins over loading and data`, () => {
      const { container } = render(c.error(leakyError()));
      expect(container.querySelector('[role="status"]')).toBeNull();
      expectCodeAndMessageOnly(container);
    });
  }

  it("states hold no controls (nothing to reach, nothing unnamed)", () => {
    for (const c of cases) {
      for (const make of [c.empty, c.loading, () => c.error(leakyError())]) {
        const { container, unmount } = render(make());
        expect(container.querySelectorAll(FOCUSABLE)).toHaveLength(0);
        unmount();
      }
    }
  });
});

describe("JournalExplorer empty, loading and error states", () => {
  const BASE = "http://api.test";
  const L = `${BASE}/ledgers/demo`;
  const okReport = { findings: [], incomplete: [], truncated: false, clean: true, complete: true };

  function explorer(routes: Parameters<typeof fakeFetch>[0]) {
    const client = createApiClient(BASE, fakeFetch(routes).fetch);
    return render(<JournalExplorer client={client} ledger="demo" />);
  }

  it("shows the empty state when the ledger has no digests", async () => {
    explorer({ [`${L}/digests`]: { body: [] }, [`${L}/verify`]: { body: okReport } });
    expect(await screen.findByText("No digests yet.")).toBeTruthy();
    expect((await screen.findAllByText(/History matches/)).length).toBeGreaterThan(0);
  });

  it("shows loading states while the routes have not answered", () => {
    const never = new Promise<Response>(() => {});
    const client = createApiClient(BASE, (() => never) as typeof fetch);
    render(<JournalExplorer client={client} ledger="demo" />);
    expect(screen.getByText(/Loading digests/)).toBeTruthy();
    expect(screen.getByText(/Verifying/)).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("shows each failing route as code and message only", async () => {
    const fail = (message: string) => ({
      status: 500,
      body: { error: "internal", message, stack: "STACK-TRACE-LEAK", detail: "SQL-LEAK" },
    });
    const { container } = explorer({
      [`${L}/digests`]: fail("digests down"),
      [`${L}/verify`]: fail("verify down"),
    });
    await waitFor(() => expect(container.querySelectorAll('[role="alert"]')).toHaveLength(2));
    const text = container.textContent ?? "";
    expect(text).toContain("digests down");
    expect(text).toContain("verify down");
    for (const leak of ["STACK-TRACE-LEAK", "SQL-LEAK"]) expect(text).not.toContain(leak);
    for (const alert of Array.from(container.querySelectorAll('[role="alert"]'))) {
      const own = (alert.textContent ?? "")
        .replace("internal", "")
        .replace(/(digests|verify) down/, "");
      expect(own.trim()).toBe("");
    }
  });
});

describe("Tab reach and accessible names", () => {
  it("RevisionHistory row buttons are reachable and named", () => {
    const { container } = render(
      <RevisionHistory
        revisions={[revision, { ...revision, seq: 9, version: 2, deleted: true }]}
        onSelect={() => {}}
      />,
    );
    expect(expectTabReachable(container)).toBe(2);
    expectAccessibleNames();
    expect(screen.getAllByRole("button")).toHaveLength(2);
  });

  it("ProofPath copy buttons are reachable and named 'Copy {name}'", async () => {
    const { container } = render(
      <ProofPath revision={good.revision} proof={good.proof} digest={good.digest} />,
    );
    await screen.findAllByText(/Verified in your browser/);
    expect(expectTabReachable(container)).toBe(good.proof.path.length + 2);
    expectAccessibleNames();
    expect(screen.getByRole("button", { name: "Copy leaf" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Copy root" })).toBeTruthy();
    good.proof.path.forEach((_, i) => {
      expect(screen.getByRole("button", { name: `Copy path node ${i + 1}` })).toBeTruthy();
    });
  });

  it("AnchorBadge link is reachable and named", () => {
    const { container } = render(<AnchorBadge anchor={anchor} />);
    expect(expectTabReachable(container)).toBe(1);
    expectAccessibleNames();
    expect(screen.getByRole("link", { name: /View block on mempool\.space/ })).toBeTruthy();
  });

  it("TamperAlarm has no controls to reach and no unnamed ones", () => {
    const { container } = render(<TamperAlarm report={report} />);
    expectTabReachable(container);
    expectAccessibleNames();
  });

  it("JournalExplorer controls are reachable and named, including copy buttons", async () => {
    const BASE = "http://api.test";
    const L = `${BASE}/ledgers/demo`;
    const client = createApiClient(
      BASE,
      fakeFetch({
        [`${L}/digests`]: { body: [digest] },
        [`${L}/verify`]: {
          body: { findings: [], incomplete: [], truncated: false, clean: true, complete: true },
        },
      }).fetch,
    );
    const { container } = render(<JournalExplorer client={client} ledger="demo" />);
    await screen.findByRole("button", { name: "Copy root" });
    expect(expectTabReachable(container)).toBeGreaterThanOrEqual(5);
    expectAccessibleNames();
    expect(screen.getByRole("textbox", { name: "Table" })).toBeTruthy();
    expect(screen.getByRole("textbox", { name: "Document id" })).toBeTruthy();
    expect(screen.getByRole("combobox", { name: /Digest/ })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Show history" })).toBeTruthy();
  });
});
