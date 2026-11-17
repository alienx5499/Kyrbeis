// @vitest-environment jsdom
// Component tests for the business view (task 15.1; proves I9.3, I14.2, I14.5).
// proves D11.1, D11.2, D11.5, D11.6, NFR.2
// No network: data comes from the fake fetch in tests/helpers.ts.
//
// Component API these tests assume (task 15.2 must implement it):
//   src/components/InvoiceList.tsx
//     export async function InvoiceList(props: { client: ApiClient; ledgerId: string; fy: number }): Promise<JSX.Element>
//   An async server component, rendered here as `render(await InvoiceList(props))`.
//   - empty (Index_Document answers 404 unknown_document): console-kit EmptyView
//     (role="status", no .spinner), no rows.
//   - error (any other ApiError): ONLY ErrorView (role="alert" holding the error code),
//     no invoice data in the DOM.
//   - filled: one element per row (data-testid="invoice-row") in date-then-number order, each
//     showing number, date, buyer, total via formatInr, and status; a footer element
//     (data-testid="invoice-total") with the BigInt sum of all totals, formatted by formatInr.
//   - exactly one request: GET document("index", indexId(fy)).
//   src/app/loading.tsx
//     export default function Loading(): JSX.Element   -> console-kit LoadingView
//     (role="status" holding a .spinner element).
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import Loading from "../src/app/loading.js";
import { Hero } from "../src/components/Hero.js";
import { InvoiceList } from "../src/components/InvoiceList.js";
import { indexId } from "../src/lib/index-id.js";
import { formatInr } from "../src/lib/inr.js";
import { clientOver, docUrl, entry, FY, indexRoutes, L } from "./helpers.js";
import { must } from "./must.js";

afterEach(cleanup);

const BIG = "250000000000000000000"; // far beyond 2^53: a float sum would be wrong

describe("invoice_list_loading_state", () => {
  it("shows the loading view with a spinner and no rows", () => {
    const { container } = render(<Loading />);
    expect(screen.getByRole("status")).toBeTruthy();
    expect(container.querySelector(".spinner")).not.toBeNull();
    expect(screen.queryAllByTestId("invoice-row")).toHaveLength(0);
  });
});

describe("invoice_list_empty_state", () => {
  it("a 404 on the Index_Document shows the empty view", async () => {
    const { client } = clientOver({});
    const { container } = render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    expect(screen.getByRole("status")).toBeTruthy();
    expect(container.querySelector(".spinner")).toBeNull();
    expect(screen.queryAllByTestId("invoice-row")).toHaveLength(0);
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

describe("invoice_list_error_state", () => {
  it("an ApiError shows only the error view and no invoice data", async () => {
    const url = docUrl("index", await indexId(FY));
    const { client } = clientOver({
      [url]: { status: 500, body: { error: "internal", message: "Something went wrong." } },
    });
    const { container } = render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    expect(screen.getByRole("alert").textContent).toContain("internal");
    expect(screen.queryAllByTestId("invoice-row")).toHaveLength(0);
    expect(screen.queryByTestId("invoice-total")).toBeNull();
    expect(container.textContent).not.toContain("INV-");
  });
});

describe("invoice_list_filled_state", () => {
  const entries = [
    entry("INV-2", "2025-05-02", "12345678", "cancelled"),
    entry("INV-1", "2025-05-01", "100"),
    entry("INV-3", "2025-05-02", BIG),
  ];

  it("shows number, date, buyer, Indian-format total and status per row, in order", async () => {
    const { client } = clientOver(await indexRoutes(entries));
    render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    const rows = screen.getAllByTestId("invoice-row");
    expect(rows).toHaveLength(3);
    const text = rows.map((r) => r.textContent ?? "");
    expect(text[0]).toContain("INV-1");
    expect(text[1]).toContain("INV-2");
    expect(text[2]).toContain("INV-3");
    expect(text[0]).toContain("2025-05-01");
    expect(text[0]).toContain("Buyer INV-1");
    expect(text[0]).toContain("₹1.00");
    expect(text[1]).toContain("₹1,23,456.78");
    expect(text[1]).toContain("cancelled");
    expect(text[2]).toContain(formatInr(BIG));
    expect(within(rows[0] as HTMLElement).getByText(/issued/)).toBeTruthy();
  });

  it("the footer total is the exact BigInt sum of every row total", async () => {
    const { client } = clientOver(await indexRoutes(entries));
    render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    const sum = (BigInt("12345678") + BigInt("100") + BigInt(BIG)).toString();
    expect(screen.getByTestId("invoice-total").textContent).toContain(formatInr(sum));
  });

  it("issues exactly one GET request, for the Index_Document", async () => {
    const { client, calls } = clientOver(await indexRoutes(entries));
    render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    expect(calls).toHaveLength(1);
    expect(calls[0]?.url).toBe(docUrl("index", await indexId(FY)));
    expect(calls[0]?.method).toBe("GET");
  });
});

describe("invoice_list_hero", () => {
  it("shows the question with its last two words highlighted and the invoice-trail Plate", () => {
    const { container } = render(<Hero />);
    const h1 = screen.getByRole("heading", { level: 1 });
    expect(h1.textContent).toBe("Who changed this invoice?");
    const mark = h1.querySelector(".kk-mark-sealed");
    expect(mark?.textContent).toBe("this invoice?");
    expect(container.querySelector("figure.kk-plate img")?.getAttribute("alt")).toContain(
      "invoices",
    );
  });

  it("claims the Bitcoin seal only once it is confirmed", () => {
    const { container } = render(<Hero />);
    expect(container.textContent).toContain("sealed to Bitcoin");
    expect(container.textContent).toContain("once the seal is confirmed");
  });
});

describe("invoice_list_status_variants", () => {
  const entries = [
    entry("INV-1", "2025-05-01", "100"),
    entry("INV-2", "2025-05-02", "12345678", "edited"),
    entry("INV-3", "2025-05-03", "200", "cancelled"),
    { ...entry("CN-1", "2025-05-04", "50"), kind: "credit_note" },
  ];

  it("issued is plain, edited has a blue note, cancelled is struck with its word", async () => {
    const { client } = clientOver(await indexRoutes(entries));
    render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    const [issued, edited, cancelled] = screen.getAllByTestId("invoice-row") as HTMLElement[];
    expect(must(issued).querySelector(".kk-note, .kk-struck")).toBeNull();
    expect(must(edited).querySelector(".kk-note")?.textContent).toContain("edited");
    expect(must(cancelled).querySelector(".kk-struck")?.textContent).toBe("cancelled");
  });

  it("cancelled_invoice_shows_struck_status_with_word", async () => {
    const { client } = clientOver(await indexRoutes(entries));
    render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    const struck = screen.getByText("cancelled");
    expect(struck.className).toContain("kk-struck");
  });

  it("a credit note is a link to its page", async () => {
    const { client } = clientOver(await indexRoutes(entries));
    render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    const link = screen.getByRole("link", { name: /CN-1/ });
    expect(link.getAttribute("href")).toBe("/invoices/invoices/id-CN-1");
  });

  it("amounts are Indian-format paisa in mono and no element has inline style", async () => {
    const { client } = clientOver(await indexRoutes(entries));
    const { container } = render(await InvoiceList({ client, ledgerId: L, fy: FY }));
    const amount = screen.getByText("₹1,23,456.78");
    expect(amount.className).toContain("mono");
    expect(container.querySelectorAll("[style]")).toHaveLength(0);
  });
});
