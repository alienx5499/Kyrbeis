// @vitest-environment jsdom
// proves D14.3, D14.4, D15.1, D15.2
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { ApiError } from "@kyrbeis/console-kit";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { type DbaFetchers, DbaFlow } from "../src/components/dba/DbaFlow.js";
import type { SandboxView } from "../src/lib/sandbox/load.js";
import { hex } from "./support/fixtures.js";
import { must } from "./support/must.js";

afterEach(cleanup);

const ids = ["a1", "a2", "a3"];
const rows = ids.map((id, i) => ({
  table: "payments",
  documentId: id,
  version: 1,
  seq: i,
  party: `Party ${i + 1}`,
  amount: String(100000 * (i + 1) + 5),
  transaction: `3131000${i}`,
  date: "2026-10-12",
}));
const altered = {
  kind: "revision_altered" as const,
  seq: 1,
  table: "payments",
  document_id: "a2",
  version: 1,
  expected_leaf: hex("1"),
  actual_leaf: hex("2"),
};
const a2Ref = { table: "payments", document_id: "a2", version: 1 };
const proofOf = (leaf: string, idx: number) => ({
  leaf_index: idx,
  tree_size: 4,
  leaf_hash: leaf,
  path: [hex("3"), hex("4")],
});
const digest = {
  id: "d1",
  tip_seq: 3,
  tree_size: 4,
  root: hex("5"),
  issued_at: "2026-01-01T00:00:00Z",
};
const view = (over: Partial<SandboxView> = {}): SandboxView => ({
  rows,
  report: { findings: [altered], incomplete: [], truncated: false, clean: false, complete: true },
  proofs: [{ ref: a2Ref, seq: 1, actualLeaf: hex("2"), proof: proofOf(hex("2"), 1), digest }],
  ...over,
});
const api = (
  v: SandboxView = view(),
): DbaFetchers & { create: ReturnType<typeof vi.fn>; load: ReturnType<typeof vi.fn> } => ({
  create: vi.fn(async () => ({ id: "sb1" })),
  load: vi.fn(async () => v),
});
const start = () => fireEvent.click(screen.getByRole("button", { name: "Create a sandbox" }));

describe("be the DBA flow", () => {
  it("sandbox_flow_shows_alarm_at_finding_row", async () => {
    const fake = api();
    const { container } = render(<DbaFlow api={fake} />);
    start();
    await waitFor(() => expect(container.querySelectorAll("[data-row]").length).toBe(3));
    expect(fake.create).toHaveBeenCalledTimes(1);
    expect(fake.load).toHaveBeenCalledWith("sb1");
    const hit = container.querySelector('[data-row="a2"]') as HTMLElement;
    expect(within(hit).getByText(/Tamper detected/)).toBeTruthy();
    expect(hit.querySelector(".kk-proof")).not.toBeNull();
    await waitFor(() =>
      expect(
        hit.querySelector(".status-failed.kk-alarm-title, .kk-proof-verdict .status-failed"),
      ).not.toBeNull(),
    );
    for (const id of ["a1", "a3"]) {
      const other = container.querySelector(`[data-row="${id}"]`) as HTMLElement;
      expect(other.querySelector(".kk-proof")).toBeNull();
      expect(other.textContent).not.toContain("Tamper detected");
    }
    expect(container.textContent).toContain("detected, not prevented");
  });

  it("gives the visitor no row choice", async () => {
    const { container } = render(<DbaFlow api={api()} />);
    start();
    await waitFor(() => expect(container.querySelectorAll("[data-row]").length).toBe(3));
    const list = container.querySelector("[data-rows]") as HTMLElement;
    const controls = list.querySelectorAll(
      "button, a, input, select, textarea, [role=button], [tabindex]",
    );
    // Only the copy buttons inside hash values may exist; none may be row selectors.
    for (const c of Array.from(controls))
      expect(c.closest(".kk-proof, .kk-card-alarm")).not.toBeNull();
    expect(container.querySelector("[aria-pressed], [role=radio], [role=option]")).toBeNull();
  });

  it("shows one short line for rate limited, disabled and empty rows", async () => {
    const limited: DbaFetchers = {
      create: async () => {
        throw new ApiError(
          "sandbox_rate_limited",
          "You've made a lot of sandboxes this hour. Try again a little later.",
        );
      },
      load: async () => view(),
    };
    const first = render(<DbaFlow api={limited} />);
    start();
    await waitFor(() =>
      expect(
        screen.getByText("You've made a lot of sandboxes this hour. Try again a little later."),
      ).toBeTruthy(),
    );
    first.unmount();
    const off: DbaFetchers = {
      create: async () => {
        throw new ApiError(
          "sandbox_disabled",
          "The sandbox is closed for now. The rest of the site still works.",
        );
      },
      load: async () => view(),
    };
    const second = render(<DbaFlow api={off} />);
    start();
    await waitFor(() =>
      expect(
        screen.getByText("The sandbox is closed for now. The rest of the site still works."),
      ).toBeTruthy(),
    );
    second.unmount();
    render(<DbaFlow api={api(view({ rows: [], proofs: [] }))} />);
    start();
    await waitFor(() => expect(screen.getByText("The sandbox has no rows to show.")).toBeTruthy());
  });

  it("shows the report only when no row is named", async () => {
    const clean = view({
      proofs: [],
      report: { findings: [], incomplete: [], truncated: false, clean: true, complete: true },
    });
    const { container } = render(<DbaFlow api={api(clean)} />);
    start();
    await waitFor(() => expect(container.querySelectorAll("[data-row]").length).toBe(3));
    expect(container.querySelector(".kk-proof")).toBeNull();
    expect(container.textContent).toContain("History matches");
  });

  it("sandbox_alarm_shows_when_finding_row_missing", async () => {
    // The altered row was dropped (unknown_document), so only a1 and a3 are listed.
    // As the loader does: finding and proof stay set even though the row is gone.
    const v = view({ rows: [must(rows[0]), must(rows[2])] });
    const { container } = render(<DbaFlow api={api(v)} />);
    start();
    await waitFor(() => expect(container.querySelectorAll("[data-row]").length).toBe(2));
    const text = container.textContent ?? "";
    expect(text).toContain("Tamper detected");
    expect(text).toContain("version 1 of document a2 in table payments");
    // The alarm sits at the top of the result, before the rows, and not inside any row.
    const alarm = container.querySelector(".kk-alarm-title") as HTMLElement;
    const list = container.querySelector("[data-rows]") as HTMLElement;
    expect(alarm.compareDocumentPosition(list) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(list.textContent).not.toContain("Tamper detected");
  });

  it("sandbox_alarm_shows_when_rows_empty", async () => {
    const v = view({ rows: [] });
    const { container } = render(<DbaFlow api={api(v)} />);
    start();
    await waitFor(() => expect(screen.getByText("The sandbox has no rows to show.")).toBeTruthy());
    expect(container.textContent).toContain("Tamper detected");
    expect(container.textContent).toContain("version 1 of document a2 in table payments");
  });

  it("sandbox_shows_failed_proof_for_every_finding", async () => {
    const second = {
      ...altered,
      seq: 0,
      document_id: "a1",
      expected_leaf: hex("6"),
      actual_leaf: hex("7"),
    };
    const v = view({
      report: {
        findings: [second, altered],
        incomplete: [],
        truncated: false,
        clean: false,
        complete: true,
      },
      proofs: [
        {
          ref: { ...a2Ref, document_id: "a1" },
          seq: 0,
          actualLeaf: hex("7"),
          proof: proofOf(hex("7"), 0),
          digest,
        },
        { ref: a2Ref, seq: 1, actualLeaf: hex("2"), proof: proofOf(hex("2"), 1), digest },
      ],
    });
    const { container } = render(<DbaFlow api={api(v)} />);
    start();
    await waitFor(() => expect(container.querySelectorAll("[data-row]").length).toBe(3));
    for (const id of ["a1", "a2"]) {
      const hit = container.querySelector(`[data-row="${id}"]`) as HTMLElement;
      expect(hit.querySelectorAll(".kk-proof").length).toBe(1);
      await waitFor(() =>
        expect(hit.querySelector(".kk-proof-verdict .status-failed")).not.toBeNull(),
      );
    }
    expect(container.querySelector('[data-row="a3"] .kk-proof')).toBeNull();
  });

  it("shows each amount in pounds with its transaction number and date", async () => {
    const { container } = render(<DbaFlow api={api()} />);
    start();
    await waitFor(() => expect(container.querySelectorAll("[data-row]").length).toBe(3));
    const a2 = (container.querySelector('[data-row="a2"]') as HTMLElement).textContent ?? "";
    expect(a2).toContain("£2,000.05");
    expect(a2).toContain("31310001");
    expect(a2).toContain("2026-10-12");
    expect(container.textContent).not.toContain("paisa");
  });

  it("credits the open data source and its licence", () => {
    render(<DbaFlow api={api()} />);
    const source = screen.getByRole("link", { name: "Bristol City Council's open spending data" });
    const credit = source.closest("p") as HTMLElement;
    expect(credit.textContent).toBe(
      "Real payments from Bristol City Council's open spending data (October 2026). Contains public sector information licensed under the Open Government Licence v3.0.",
    );
    const hrefs = within(credit)
      .getAllByRole("link")
      .map((a) => a.getAttribute("href"));
    expect(hrefs).toEqual([
      "https://www.data.gov.uk/dataset/2dd91623-cbbc-4837-ba9f-1cfd1f38bb07/local-authority-spend-over-500-bristol-city-council",
      "https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/",
    ]);
  });

  it("uses no inline style objects and no em dashes", () => {
    const { container } = render(<DbaFlow api={api()} />);
    expect(container.innerHTML).not.toContain("style=");
    expect(container.textContent).not.toContain("\u2014");
    for (const f of [
      "components/dba/DbaFlow.tsx",
      "components/dba/SandboxRows.tsx",
      "app/dba/page.tsx",
      "lib/sandbox/client.ts",
    ]) {
      const src = readFileSync(join(process.cwd(), "src", f), "utf8");
      expect(src).not.toContain("\u2014");
      expect(src).not.toMatch(/style=\{/);
    }
  });
});
