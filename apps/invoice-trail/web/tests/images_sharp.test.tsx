// proves N3
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { ART, type ArtName } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";
import config from "../next.config.js";
import { ArtImage } from "../src/components/ArtImage.js";

const ROOT = join(import.meta.dirname, "..");

function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = join(dir, e.name);
    if (e.isDirectory()) return sources(p);
    return /\.tsx?$/.test(e.name) ? [p] : [];
  });
}

describe("N3 sharp images", () => {
  it("every_image_has_sizes_and_quality_95", () => {
    for (const name of Object.keys(ART) as ArtName[]) {
      const el = ArtImage({ name, sizes: "(min-width: 900px) 520px, 100vw" });
      expect(el.props.quality, `${name} quality`).toBe(95);
      expect(el.props.sizes, `${name} sizes`).toBe("(min-width: 900px) 520px, 100vw");
    }
    const bare = sources(join(ROOT, "src")).filter(
      (f) =>
        !f.endsWith("ArtImage.tsx") && /from\s+["']next\/image["']/.test(readFileSync(f, "utf8")),
    );
    expect(bare).toEqual([]);
  });

  it("next_config_allows_quality_95", () => {
    expect(config.images?.qualities).toContain(95);
  });

  it("hero_image_preloads", () => {
    const el = ArtImage({ name: "invoice-trail", sizes: "100vw", preload: true });
    expect(el.props.preload).toBe(true);
  });
  it("next_config_skips_3840_and_keeps_images_31_days", () => {
    expect(config.images?.deviceSizes).not.toContain(3840);
    expect(config.images?.minimumCacheTTL).toBe(2678400);
  });
  it("public_art_has_a_webp_for_each_manifest_entry", () => {
    const used = new Set<string>();
    for (const file of sources(join(ROOT, "src"))) {
      for (const m of readFileSync(file, "utf8").matchAll(/name=\{?"([^"]+)"/g)) {
        if (m[1] !== undefined && m[1] in ART) used.add(m[1]);
      }
    }
    expect(used.size).toBeGreaterThan(0);
    for (const name of used) {
      const file = ART[name as ArtName].file;
      expect(existsSync(join(ROOT, "public", "art", file)), file).toBe(true);
    }
  });
});
