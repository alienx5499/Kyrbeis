// proves S10.2
import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const components = new URL("../src/components/", import.meta.url);
const read = (name: string) => readFileSync(new URL(name, components), "utf8");
const files = readdirSync(components).filter((n) => /\.tsx$/.test(n));
const defines = /(?:function\s+Status\b|const\s+Status\b)/;

describe("status_badge_single_source", () => {
  it("exactly one components file defines Status, and it exports it", () => {
    const owners = files.filter((n) => defines.test(read(n)));
    expect(owners).toHaveLength(1);
    expect(read(owners[0] as string)).toMatch(/export\s+(?:function|const)\s+Status\b/);
  });

  it("InvoiceList and InvoiceDetail both import Status and define none", () => {
    for (const name of ["InvoiceList.tsx", "InvoiceDetail.tsx"]) {
      const source = read(name);
      expect(source, name).toMatch(/import\s*\{[^}]*\bStatus\b[^}]*\}\s*from/);
      expect(source, name).not.toMatch(defines);
    }
  });
});
