// Tools such as the Vercel dashboard ask for /favicon.ico; every zone must serve one.
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../../..");

it.each(["site/web", "apps/agent-witness/web", "apps/invoice-trail/web"])(
  "%s ships favicon.ico and an apple-icon.png in its app folder",
  (web) => {
    expect(existsSync(join(ROOT, web, "src/app/favicon.ico"))).toBe(true);
    expect(existsSync(join(ROOT, web, "src/app/apple-icon.png"))).toBe(true);
  },
);

it.each(["site/web", "apps/agent-witness/web", "apps/invoice-trail/web"])(
  "%s counts visits with Vercel Web Analytics",
  async (web) => {
    const { readFileSync } = await import("node:fs");
    const layout = readFileSync(join(ROOT, web, "src/app/layout.tsx"), "utf8");
    expect(layout).toContain('from "@vercel/analytics/next"');
    expect(layout).toMatch(/<Analytics\s*\/>/);
  },
);

// Width and height from a PNG's IHDR chunk.
function pngSize(path: string): [number, number] {
  const b = readFileSync(path);
  return [b.readUInt32BE(16), b.readUInt32BE(20)];
}

it.each(["site/web", "apps/agent-witness/web", "apps/invoice-trail/web"])(
  "%s serves sharp 256 px light and dark tab icons and a favicon up to 256 px",
  (web) => {
    for (const name of ["logo-mark-256.png", "logo-mark-ink-256.png"]) {
      expect(pngSize(join(ROOT, web, "public/art", name))).toEqual([256, 256]);
    }
    expect(readFileSync(join(ROOT, web, "src/app/layout.tsx"), "utf8")).toContain(
      "logo-mark-ink-256.png",
    );
    const ico = readFileSync(join(ROOT, web, "src/app/favicon.ico"));
    const sizes = Array.from({ length: ico.readUInt16LE(4) }, (_, i) => ico[6 + i * 16] || 256);
    expect(sizes).toContain(256);
  },
);
