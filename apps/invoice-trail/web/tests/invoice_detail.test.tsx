// @vitest-environment jsdom
// Component tests for the CA view (task 15.1; proves I9.4, I14.3, I14.5).
// proves D11.3, D11.4, D11.5, D11.6, NFR.2
// No network: data comes from the fake fetch in tests/helpers.ts.
//
// Component API these tests assume (task 15.3 must implement it):
//   src/components/InvoiceDetail.tsx
//     export function InvoiceDetail(props: { detail: InvoiceDetailResult }): JSX.Element
//   Props-only; lib/invoiceDetail.ts loadInvoiceDetail(client, ledgerId, id) makes the requests.
//   Load = exactly 5 GET requests whatever the revision count: history("invoices", id),
//   digests, inclusionProof for the NEWEST revision against the smallest digest whose tip_seq
//   covers it, anchor(digest) and head(newest digest). unknown_anchor is not an error (AnchorBadge empty state).
//   Without a covering digest only history and digests are requested.
//   - empty (history 404 unknown_document): EmptyView (role="status"), no blocks.
//   - error (other ApiError): ONLY ErrorView (role="alert" with the code), no invoice data.
//   - filled: one element per revision (data-testid="revision-block"), oldest first. Each
//     shows editor (meta.actor), reason, time (meta.at) and an element
//     data-testid="changed-fields" listing the top-level data keys that differ from the
//     previous revision (lib/diff.ts changedFields).
//   - the newest block renders console-kit ProofPath (aria-label "Inclusion proof") and one
//     console-kit AnchorBadge ("Anchor pending") appears in the view; every older block
//     renders LazyProof, a button named /load proof/i.
//   - a link a[href="/invoices/api/bundle/<id>"] (Bundle download), no other method than GET.

import { type ApiClient, ApiError } from "@kyrbeis/console-kit";
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import Loading from "../src/app/loading.js";
import { InvoiceDetail } from "../src/components/InvoiceDetail.js";
import { loadInvoiceDetail } from "../src/lib/invoiceDetail.js";
import { caRoutes, clientOver, DOC, digestsUrl, hexOf, historyUrl, L } from "./helpers.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});
const view = async (client: ApiClient) =>
  InvoiceDetail({ detail: await loadInvoiceDetail(client, L, DOC) });

describe("invoice_detail_component_does_not_fetch", () => {
  it("invoice_detail_component_does_not_fetch", async () => {
    const seen: string[] = [];
    const forbidden = (async (input: unknown) => {
      seen.push(String(input));
      throw new Error(`InvoiceDetail fetched ${String(input)}`);
    }) as unknown as typeof fetch;
    const { client, calls } = clientOver(caRoutes(2));
    const detail = await loadInvoiceDetail(client, L, DOC);
    expect(calls).toHaveLength(5);
    vi.stubGlobal("fetch", forbidden);
    const { container } = render(InvoiceDetail({ detail }));
    expect(container.querySelectorAll('[data-testid="revision-block"]')).toHaveLength(2);
    expect(seen).toEqual([]);
    expect(calls).toHaveLength(5);
  });
});

describe("invoice_detail_fixed_request_count", () => {
  for (const n of [1, 2, 6]) {
    it(`issues exactly 5 GET requests for ${n} revision(s)`, async () => {
      const { client, calls } = clientOver(caRoutes(n));
      render(await view(client));
      expect(calls).toHaveLength(5);
      expect(calls.every((c) => c.method === "GET")).toBe(true);
      expect(calls.every((c) => !c.headers.has("authorization"))).toBe(true);
      const urls = calls.map((c) => c.url);
      expect(urls[0]).toBe(historyUrl());
      expect(urls).toContain(digestsUrl);
      expect(urls.some((u) => u.includes(`/proofs/inclusion?seq=${n}&digest=dg-1`))).toBe(true);
      expect(urls.some((u) => u.endsWith("/anchors/dg-1"))).toBe(true);
    });
  }

  it("without a covering digest asks only for history and digests", async () => {
    const { client, calls } = clientOver(caRoutes(2, false));
    render(await view(client));
    expect(calls).toHaveLength(2);
    expect(document.body.textContent).toContain("No proof to check.");
    expect(document.body.textContent).toContain("No anchor yet.");
  });
});

describe("invoice_detail_empty_and_error_states", () => {
  it("a 404 history shows the empty view and no blocks", async () => {
    const { client } = clientOver({});
    render(await view(client));
    expect(screen.getByRole("status")).toBeTruthy();
    expect(screen.queryAllByTestId("revision-block")).toHaveLength(0);
  });

  it("an ApiError shows only the error view and no invoice data", async () => {
    const routes = {
      ...caRoutes(3),
      [digestsUrl]: {
        status: 500,
        body: {
          error: "internal",
          message: "Something went wrong on the server. Reload to try again.",
        },
      },
    };
    const { client } = clientOver(routes);
    const { container } = render(await view(client));
    expect(screen.getByRole("alert").textContent).toContain("internal");
    expect(screen.queryAllByTestId("revision-block")).toHaveLength(0);
    for (const leaked of ["INV-7", "Asha Traders", "editor-0", "reason-1", hexOf("e")]) {
      expect(container.textContent).not.toContain(leaked);
    }
    expect(new ApiError("internal", "x").code).toBe("internal");
  });
});

describe("invoice_detail_filled_state", () => {
  it("shows every revision with editor, reason, time and changed fields", async () => {
    const { client } = clientOver(caRoutes(4));
    render(await view(client));
    const blocks = screen.getAllByTestId("revision-block");
    expect(blocks).toHaveLength(4);
    blocks.forEach((b, i) => {
      expect(b.textContent).toContain(`editor-${i}`);
      expect(b.textContent).toContain(`reason-${i}`);
      expect(b.textContent).toContain(`${i + 1} Apr 2026, 10:00 UTC`);
    });
    const changed = (i: number) =>
      within(blocks[i] as HTMLElement).getByTestId("changed-fields").textContent ?? "";
    expect(changed(1)).toContain("buyer");
    expect(changed(1)).toContain("total");
    expect(changed(1)).not.toContain("number");
    expect(changed(2)).toContain("note");
    expect(changed(2)).not.toContain("buyer");
  });

  it("proves the newest revision on load, with the anchor, and defers older ones", async () => {
    const { client } = clientOver(caRoutes(3));
    render(await view(client));
    const blocks = screen.getAllByTestId("revision-block");
    expect(within(blocks[2] as HTMLElement).getByLabelText("Inclusion proof")).toBeTruthy();
    expect(
      within(blocks[2] as HTMLElement).queryByRole("button", { name: /load proof/i }),
    ).toBeNull();
    for (const i of [0, 1]) {
      const block = within(blocks[i] as HTMLElement);
      expect(block.getByRole("button", { name: /load proof/i })).toBeTruthy();
      expect(block.queryByLabelText("Inclusion proof")).toBeNull();
    }
    expect(document.body.textContent).toContain("Anchor pending");
  });

  it("links the Bundle download to /api/bundle/[id]", async () => {
    const { client } = clientOver(caRoutes(2));
    const { container } = render(await view(client));
    const link = container.querySelector<HTMLAnchorElement>(
      `a[href="/invoices/api/bundle/${DOC}"]`,
    );
    expect(link).not.toBeNull();
  });
});

describe("invoice_detail_loading_state", () => {
  it("shows the loading view with no revision blocks", () => {
    render(<Loading />);
    expect(screen.getByRole("status")).toBeTruthy();
    expect(screen.queryAllByTestId("revision-block")).toHaveLength(0);
  });
});

describe("invoice_detail_sketch_look", () => {
  it("shows the invoice as a paper card above the revisions", async () => {
    const { client } = clientOver(caRoutes(2));
    const { container } = render(await view(client));
    const card = container.querySelector(".kk-card");
    expect(card?.textContent).toContain("INV-7");
    expect(card?.querySelector('[data-testid="revision-block"]')).toBeNull();
  });

  it("numbers each revision with a StepNumber", async () => {
    const { client } = clientOver(caRoutes(3));
    render(await view(client));
    screen.getAllByTestId("revision-block").forEach((b, i) => {
      expect(b.querySelector(".kk-step")?.textContent).toBe(String(i + 1));
    });
  });

  it("writes the reason in blue italic", async () => {
    const { client } = clientOver(caRoutes(2));
    render(await view(client));
    screen.getAllByTestId("revision-block").forEach((b, i) => {
      expect(b.querySelector(".kk-note")?.textContent).toContain(`reason-${i}`);
    });
  });

  it("strikes the old value and shows the new value beside it, amounts in Indian format", async () => {
    const { client } = clientOver(caRoutes(2));
    render(await view(client));
    const second = within(screen.getAllByTestId("revision-block")[1] as HTMLElement);
    const struck = [...second.getByTestId("changed-fields").querySelectorAll(".kk-struck")];
    expect(struck.map((e) => e.textContent)).toEqual(["Asha Traders", "₹1,000.00"]);
    expect(struck.map((e) => e.nextElementSibling?.textContent)).toEqual([
      "Bharat Stores",
      "₹1,500.00",
    ]);
    expect(struck[1]?.className).toContain("mono");
    const first = within(screen.getAllByTestId("revision-block")[0] as HTMLElement);
    expect(first.getByTestId("changed-fields").querySelector(".kk-struck")).toBeNull();
  });

  it("shows an AnchorBadge with the seal picture in every revision", async () => {
    const { client } = clientOver(caRoutes(3));
    render(await view(client));
    for (const b of screen.getAllByTestId("revision-block")) {
      expect(b.textContent).toContain("Anchor pending");
      expect(within(b).getByRole("img", { name: /wax seal/i })).toBeTruthy();
    }
  });

  it("offers a Download proof bundle button as a GET link", async () => {
    const { client } = clientOver(caRoutes(2));
    render(await view(client));
    const link = screen.getByRole("link", { name: "Download proof bundle" });
    expect(link.getAttribute("href")).toBe(`/invoices/api/bundle/${DOC}`);
    expect(link.className).toContain("kk-btn");
  });

  it("uses no inline style objects", async () => {
    const { client } = clientOver(caRoutes(3));
    const { container } = render(await view(client));
    expect(container.querySelectorAll("[style]:not(img)")).toHaveLength(0);
  });
});
