// Tests for formatInr and Indian digit grouping (task 14.1; proves I14.4).
// Interface: src/lib/inr.ts formatInr(paisa: string): string (BigInt/string math only).
// The remaining module interfaces are documented at the top of data.test.ts.
import fc from "fast-check";
import { describe, expect, it } from "vitest";
import { formatInr } from "../src/lib/inr.js";
import { toInvoiceRows } from "../src/lib/translate.js";
import { entry, indexDoc } from "./helpers.js";
import { must } from "./must.js";

describe("formatInr", () => {
  it("formats 12345678 paisa as ₹1,23,456.78", () => {
    expect(formatInr("12345678")).toBe("₹1,23,456.78");
  });

  it("formats small values with padding", () => {
    expect(formatInr("0")).toBe("₹0.00");
    expect(formatInr("5")).toBe("₹0.05");
    expect(formatInr("99")).toBe("₹0.99");
    expect(formatInr("100")).toBe("₹1.00");
    expect(formatInr("99999")).toBe("₹999.99");
    expect(formatInr("100000")).toBe("₹1,000.00");
    expect(formatInr("10000000")).toBe("₹1,00,000.00");
  });

  it("formats negative values (credit notes)", () => {
    expect(formatInr("-12345678")).toBe("-₹1,23,456.78");
    expect(formatInr("-5")).toBe("-₹0.05");
  });

  it("is exact above 2^53 paisa", () => {
    expect(formatInr("90071992547409931")).toBe("₹90,07,19,92,54,74,099.31");
  });
});

describe("formatInr pins", () => {
  // proves H7.3
  it("formatInr_negative_zero_has_no_sign", () => {
    expect(formatInr("-0")).toBe("₹0.00");
    expect(formatInr("-000")).toBe("₹0.00");
  });

  it("formatInr_strips_leading_zeros", () => {
    expect(formatInr("0005")).toBe("₹0.05");
    expect(formatInr("000100000")).toBe("₹1,000.00");
    expect(formatInr("-0012345678")).toBe("-₹1,23,456.78");
  });

  it("formatInr_rejects_malformed", () => {
    for (const bad of [
      "",
      "-",
      "--5",
      "+5",
      "1.5",
      "12abc",
      "abc12",
      " 5",
      "5 ",
      "5\n",
      "1e3",
      "1,000",
    ]) {
      expect(() => formatInr(bad), JSON.stringify(bad)).toThrow("malformed paisa amount");
    }
  });
});

describe("Feature: invoice-trail, Property 9: Indian formatting groups correctly", () => {
  // proves I14.4
  it("groups digits as 2-digit groups ending in one 3-digit group with two fraction digits", () => {
    const paisa = fc
      .tuple(fc.boolean(), fc.bigInt({ min: 0n, max: 10n ** 20n }))
      .map(([neg, n]) => ({
        neg: neg && n !== 0n,
        text: (neg && n !== 0n ? "-" : "") + n.toString(),
      }));
    fc.assert(
      fc.property(paisa, ({ neg, text }) => {
        const out = formatInr(text);
        const digitsIn = text.replace("-", "").padStart(3, "0");
        expect(out.startsWith(neg ? "-₹" : "₹")).toBe(true);
        const body = out.slice(neg ? 2 : 1);
        const [whole, fraction, ...rest] = body.split(".");
        expect(rest).toEqual([]);
        expect(fraction).toMatch(/^\d{2}$/);
        expect(whole).toMatch(/^(\d{1,3}|\d{1,2}(,\d{2})*,\d{3})$/);
        expect(must(whole).replaceAll(",", "") + fraction).toBe(
          digitsIn.replace(/^0+(?=\d{3})/, ""),
        );
        expect(must(whole).replace(/^0+(?=\d)/, "")).toBe(whole);
      }),
      { numRuns: 256 },
    );
  });
});

describe("totals use BigInt", () => {
  it("sums paisa strings exactly beyond 2^53", () => {
    const rows = toInvoiceRows(
      indexDoc([
        entry("A1", "2026-04-01", "9007199254740993"),
        entry("A2", "2026-04-02", "1"),
        entry("A3", "2026-04-03", "-4"),
      ]),
    );
    const sum = rows.reduce((acc, r) => acc + BigInt(r.total), 0n);
    expect(sum).toBe(9007199254740990n);
    expect(formatInr(sum.toString())).toBe("₹9,00,71,99,25,47,409.90");
  });
});
