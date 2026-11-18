// @vitest-environment jsdom
// proves N8
// Each invoice row has five cells marked data-col, in this order: number, date,
// buyer, total, status. The total cell carries the `mono` and `kk-right` classes.
// The financial-year switcher (FySwitch.tsx, mounted by page.tsx) stays rendered.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { FySwitch } from "../src/components/FySwitch.js";
import { InvoiceList } from "../src/components/InvoiceList.js";
import { clientOver, entry, FY, indexRoutes, L } from "./helpers.js";
import { must } from "./must.js";

afterEach(cleanup);

describe("invoice_rows_compact_and_aligned", () => {
  it("lays each row out as number, date, buyer, total, status with a mono right-aligned total", async () => {
    const { client } = clientOver(
      await indexRoutes([entry("INV-1", "2025-05-01", "12345678", "cancelled")]),
    );
    render(
      <>
        <FySwitch years={[FY]} shown={FY} />
        {await InvoiceList({ client, ledgerId: L, fy: FY })}
      </>,
    );
    const row = must(screen.getAllByTestId("invoice-row")[0]);
    const cells = Array.from(row.querySelectorAll("[data-col]"));
    expect(cells.map((c) => c.getAttribute("data-col"))).toEqual([
      "number",
      "date",
      "buyer",
      "total",
      "status",
    ]);
    const total = must(cells[3]);
    expect(total.classList.contains("mono")).toBe(true);
    expect(total.classList.contains("kk-right")).toBe(true);
    expect(screen.getByRole("navigation", { name: "Financial year" })).toBeTruthy();
  });

  it("draws light rows inside one card, never a card per invoice", async () => {
    const { client } = clientOver(
      await indexRoutes([
        entry("INV-1", "2025-05-01", "12345678", "issued"),
        entry("INV-2", "2025-05-02", "200", "issued"),
      ]),
    );
    const { container } = render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    const rows = screen.getAllByTestId("invoice-row");
    expect(rows).toHaveLength(2);
    for (const row of rows) expect(row.querySelector("[class*='kk-card']")).toBeNull();
    const list = must(container.querySelector("ul.kk-inv-list"));
    expect(list.closest("[class*='kk-card']")).not.toBeNull();
  });
});
