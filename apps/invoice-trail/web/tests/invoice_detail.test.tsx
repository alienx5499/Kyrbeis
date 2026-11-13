// @vitest-environment jsdom
// Component tests for the CA view (task 15.1; proves I9.4, I14.3, I14.5).
// No network: data comes from the fake fetch in tests/helpers.ts.
//
// Component API these tests assume (task 15.3 must implement it):
//   src/components/InvoiceDetail.tsx
//     export async function InvoiceDetail(props: { client: ApiClient; ledgerId: string; id: string }): Promise<JSX.Element>
//   An async server component, rendered here as `render(await InvoiceDetail(props))`.
//   Load = exactly 4 GET requests whatever the revision count: history("invoices", id),
//   digests, inclusionProof for the NEWEST revision against the smallest digest whose tip_seq
//   covers it, and anchor(digest). unknown_anchor is not an error (AnchorBadge empty state).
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
//   - a link a[href="/api/bundle/<id>"] (Bundle download), no other method than GET.
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { ApiError } from "@kyrbeis/console-kit";
import { InvoiceDetail } from "../src/components/InvoiceDetail.js";
import { DOC, L, caRoutes, clientOver, digestsUrl, hexOf, historyUrl } from "./helpers.js";

afterEach(cleanup);
const view = (client: Parameters<typeof InvoiceDetail>[0]["client"]) =>
  InvoiceDetail({ client, ledgerId: L, id: DOC });

describe("invoice_detail_fixed_request_count", () => {
  for (const n of [1, 2, 6]) {
    it(`issues exactly 4 GET requests for ${n} revision(s)`, async () => {
      const { client, calls } = clientOver(caRoutes(n));
      render(await view(client));
      expect(calls).toHaveLength(4);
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
      [digestsUrl]: { status: 500, body: { error: "internal", message: "Something went wrong." } },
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
      expect(b.textContent).toContain(`2026-04-0${i + 1}T10:00:00Z`);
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
    expect(within(blocks[2] as HTMLElement).queryByRole("button", { name: /load proof/i })).toBeNull();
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
    const link = container.querySelector<HTMLAnchorElement>(`a[href="/api/bundle/${DOC}"]`);
    expect(link).not.toBeNull();
  });
});
