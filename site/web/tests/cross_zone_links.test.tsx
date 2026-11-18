// proves T12.1
import { existsSync } from "node:fs";
import { join } from "node:path";
import { ZONE_PATHS } from "@kyrbeis/console-kit";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import { AppHeader } from "../src/components/AppHeader.js";

vi.mock("next/navigation", () => ({ usePathname: () => "/" }));

const apps = join(import.meta.dirname, "..", "..", "..", "apps");
// Page directories of the two Zones, by the path prefix the Site gives each.
const zones = [
  ["/witness", join(apps, "agent-witness", "web", "src", "app")],
  ["/invoices", join(apps, "invoice-trail", "web", "src", "app")],
] as const;

function resolves(href: string): boolean {
  const zone = zones.find(([prefix]) => href === prefix || href.startsWith(`${prefix}/`));
  if (!zone) return false;
  return existsSync(join(zone[1], href.slice(zone[0].length), "page.tsx"));
}

describe("cross_zone_links_resolve", () => {
  it("The Site links to the other zones only by ZONE_PATHS values, and each is a real page", () => {
    const html = renderToStaticMarkup(<AppHeader />);
    const hrefs = [...html.matchAll(/href="([^"]*)"/g)].map((m) => m[1] ?? "");
    const cross = hrefs.filter((h) => zones.some(([prefix]) => h.startsWith(prefix)));
    expect(cross.length).toBeGreaterThan(0);
    const known = Object.values(ZONE_PATHS);
    for (const href of cross) {
      expect(known, href).toContain(href);
      expect(resolves(href), href).toBe(true);
    }
  });
});
