// @vitest-environment jsdom
// proves H13.3, H13.4, H13.5

import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import RootLayout, { metadata } from "../src/app/layout.js";
import { Hero } from "../src/components/Hero.js";
import { InvoiceDetail } from "../src/components/InvoiceDetail.js";
import { InvoiceList } from "../src/components/InvoiceList.js";
import { LazyProof } from "../src/components/LazyProof.js";
import { BASE_PATH } from "../src/lib/basePath.js";
import {
  caRoutes,
  clientOver,
  DOC,
  digestFor,
  entry,
  FY,
  inclusionFor,
  indexRoutes,
  invoiceHistory,
  L,
} from "./helpers.js";
import { must } from "./must.js";

vi.mock("next/navigation", () => ({ usePathname: () => "/" }));
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

/** Same-site paths of the other app and the Site root, allowed in the header (H13.5). */
const SITE_PATHS = ["/", "/witness", "/witness/dba", "/invoices"];

function urls(html: string): string[] {
  const out: string[] = [];
  for (const m of html.matchAll(/\s(href|src|srcSet|srcset)="([^"]*)"/g)) {
    const value = (m[2] ?? "").replaceAll("&amp;", "&");
    if (m[1]?.toLowerCase() === "srcset") {
      for (const part of value.split(",")) out.push(part.trim().split(/\s+/)[0] ?? "");
    } else {
      out.push(value);
    }
  }
  return out.filter((u) => u !== "");
}

/** Next adds the base path to `/_next/*` itself; the picture's own `url` parameter is ours. */
function ourPath(url: string): string {
  if (url.startsWith("/_next/image?")) {
    return new URL(url, "http://x").searchParams.get("url") ?? "";
  }
  return url;
}

function inside(url: string): boolean {
  if (url.startsWith("#") || /^https?:\/\//.test(url)) return true;
  if (SITE_PATHS.includes(url.split(/[?#]/)[0] ?? "")) return true;
  return url === BASE_PATH || url.startsWith(`${BASE_PATH}/`) || url.startsWith(`${BASE_PATH}#`);
}

describe("every_href_stays_inside_base_path", () => {
  it("starts every same-site path of layout, header and home with the Base_Path", async () => {
    const entries = [
      entry("INV-1", "2025-05-01", "100"),
      { ...entry("CN-1", "2025-05-03", "50"), kind: "credit_note" },
    ];
    const { client } = clientOver(await indexRoutes(entries));
    const list = await InvoiceList({ client, ledgerId: L, fy: FY });
    const detail = await InvoiceDetail({
      client: clientOver(caRoutes(2)).client,
      ledgerId: L,
      id: DOC,
    });
    const html = renderToStaticMarkup(
      <RootLayout>
        <Hero />
        {list}
        {detail}
      </RootLayout>,
    );
    const all = urls(html).map(ourPath);
    expect(all.length).toBeGreaterThan(5);
    expect(all.some((u) => u.includes("/art/"))).toBe(true);
    expect(all.some((u) => u.includes("/api/bundle/"))).toBe(true);
    expect(all.filter((u) => !inside(u))).toEqual([]);
  });

  it("starts every favicon url with the Base_Path", () => {
    const icons = metadata.icons as { url: string }[];
    expect(icons.length).toBe(2);
    for (const icon of icons) expect(icon.url.startsWith(`${BASE_PATH}/art/`)).toBe(true);
  });

  it("is a Zone at /invoices", () => {
    expect(BASE_PATH).toBe("/invoices");
  });
});

describe("base_path_matches_next_config", () => {
  it("has the same literal in basePath.ts and next.config.ts", () => {
    const config = readFileSync(resolve(process.cwd(), "next.config.ts"), "utf8");
    const lib = readFileSync(resolve(process.cwd(), "src/lib/basePath.ts"), "utf8");
    const inConfig = /basePath:\s*"([^"]+)"/.exec(config)?.[1];
    const inLib = /BASE_PATH\s*=\s*"([^"]+)"/.exec(lib)?.[1];
    expect(inConfig).toBe("/invoices");
    expect(inLib).toBe(inConfig);
  });
});

describe("fetch_callers_send_prefixed_path", () => {
  it("LazyProof.tsx prefixes its proof request", async () => {
    const seen: string[] = [];
    vi.stubGlobal("fetch", async (input: unknown) => {
      seen.push(String(input));
      return new Response(JSON.stringify(inclusionFor(1)), { status: 200 });
    });
    const revision = must(invoiceHistory(3)[0]);
    render(<LazyProof revision={revision} digest={digestFor("dg-1", 3)} />);
    fireEvent.click(screen.getByRole("button", { name: /load proof/i }));
    await waitFor(() => expect(seen).toHaveLength(1));
    expect(seen[0]).toBe(`${BASE_PATH}/api/proof?seq=1&digest=dg-1`);
  });
});
