// proves D13.7
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const text = readFileSync(join(import.meta.dirname, "..", "..", "..", ".env.example"), "utf8");
const lines = text.split("\n").map((l) => l.trim());

describe("env_example_lists_site_urls", () => {
  it("lists both site URL names with empty values", () => {
    expect(lines).toContain("NEXT_PUBLIC_AGENT_WITNESS_URL=");
    expect(lines).toContain("NEXT_PUBLIC_INVOICE_TRAIL_URL=");
  });
});
