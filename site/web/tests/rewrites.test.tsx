// proves H13.1, H13.2, H13.5
import { readFileSync } from "node:fs";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import config from "../next.config.js";
import Home from "../src/app/page.js";
import { NAV } from "../src/lib/nav.js";

const AW = "NEXT_PUBLIC_AGENT_WITNESS_URL";
const IT = "NEXT_PUBLIC_INVOICE_TRAIL_URL";

async function rewritesWith(aw: string | undefined, it: string | undefined) {
  const saved = { aw: process.env[AW], it: process.env[IT] };
  try {
    if (aw === undefined) delete process.env[AW];
    else process.env[AW] = aw;
    if (it === undefined) delete process.env[IT];
    else process.env[IT] = it;
    return await config.rewrites?.();
  } finally {
    if (saved.aw === undefined) delete process.env[AW];
    else process.env[AW] = saved.aw;
    if (saved.it === undefined) delete process.env[IT];
    else process.env[IT] = saved.it;
  }
}

afterEach(() => vi.unstubAllEnvs());

describe("site_rewrites_both_zones", () => {
  // A bare zone root must not gain a trailing slash: the zone redirects "/witness/" to
  // "/witness", which the site would rewrite again, looping forever.
  it("rewrites a bare zone root without a trailing slash", async () => {
    const rules = (await rewritesWith("https://aw.example", "https://it.example")) as {
      source: string;
      destination: string;
    }[];
    expect(rules.find((r) => r.source === "/witness")?.destination).toBe(
      "https://aw.example/witness",
    );
    expect(rules.find((r) => r.source === "/invoices")?.destination).toBe(
      "https://it.example/invoices",
    );
  });

  it("points both zones at the origins from the environment", async () => {
    expect(await rewritesWith("https://aw.example", "https://it.example")).toEqual([
      { source: "/witness", destination: "https://aw.example/witness" },
      { source: "/witness/:path+", destination: "https://aw.example/witness/:path+" },
      { source: "/invoices", destination: "https://it.example/invoices" },
      { source: "/invoices/:path+", destination: "https://it.example/invoices/:path+" },
    ]);
  });

  it("falls back to the local origins when the variables are unset", async () => {
    expect(await rewritesWith(undefined, undefined)).toEqual([
      { source: "/witness", destination: "http://localhost:3001/witness" },
      { source: "/witness/:path+", destination: "http://localhost:3001/witness/:path+" },
      { source: "/invoices", destination: "http://localhost:3002/invoices" },
      { source: "/invoices/:path+", destination: "http://localhost:3002/invoices/:path+" },
    ]);
  });

  it("keeps the environment as it was", async () => {
    const before = { aw: process.env[AW], it: process.env[IT] };
    await rewritesWith("https://aw.example", undefined);
    expect({ aw: process.env[AW], it: process.env[IT] }).toEqual(before);
  });
});

describe("site_rewrites_use_shared_zone_paths", () => {
  it("builds rewrite sources from the shared zone list, not path literals", () => {
    const source = readFileSync(new URL("../next.config.ts", import.meta.url), "utf8");
    expect(source).toContain("ZONE_PATHS.witness");
    expect(source).toContain("ZONE_PATHS.invoices");
    expect(source).not.toMatch(/source:\s*["`]\//);
  });
});

describe("site_links_are_same_site_paths", () => {
  it("renders the home with hrefs that hold no origin", () => {
    vi.stubEnv(AW, "https://aw.example");
    vi.stubEnv(IT, "https://it.example");
    const hrefs = [...renderToStaticMarkup(<Home />).matchAll(/href="([^"]*)"/g)].map((m) => m[1]);
    expect(hrefs).toContain("/witness");
    expect(hrefs).toContain("/invoices");
    expect(hrefs).toContain("/witness/dba");
    // Only the three "Why it matters" source links leave the site; no link holds an app origin.
    expect(hrefs.filter((h) => /^https?:/.test(h ?? ""))).toHaveLength(3);
    for (const h of hrefs) expect(h).not.toMatch(/aw\.example|it\.example/);
  });

  it("gives the header same-site paths", () => {
    vi.stubEnv(AW, "https://aw.example");
    vi.stubEnv(IT, "https://it.example");
    expect(NAV.map((n) => n.href)).toEqual(["/", "/witness", "/invoices", "/witness/dba"]);
  });
});
