// Tests for formatGbp: pence strings shown as pounds with two decimals.
import { describe, expect, it } from "vitest";
import { formatGbp } from "../src/lib/sandbox/gbp.js";

describe("formatGbp", () => {
  it.each([
    ["409486", "£4,094.86"],
    ["9409486", "£94,094.86"],
    ["145812547", "£1,458,125.47"],
    ["130000", "£1,300.00"],
    ["-1533675", "-£15,336.75"],
    ["5", "£0.05"],
    ["0", "£0.00"],
    ["-0", "£0.00"],
    ["000123", "£1.23"],
    ["-5", "-£0.05"],
    ["-000", "£0.00"],
    ["100", "£1.00"],
    ["99999", "£999.99"],
    ["100000", "£1,000.00"],
    ["900719925474099312", "£9,007,199,254,740,993.12"],
    ["-123456789012345678901234", "-£1,234,567,890,123,456,789,012.34"],
  ])("formats %s as %s", (pence, want) => {
    expect(formatGbp(pence)).toBe(want);
  });

  it.each(["", "1.5", "12a", "--1", " 1"])("shows malformed %j unchanged", (bad) => {
    expect(formatGbp(bad)).toBe(bad);
  });
});
