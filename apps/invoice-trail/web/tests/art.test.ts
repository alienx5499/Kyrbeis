// proves D15.4, D15.5, D15.6
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { ART, type ArtName } from "@kyrbeis/console-kit";
import { describe, expect, it } from "vitest";

const ROOT = join(import.meta.dirname, "..");
const ART_DIR = join(ROOT, "public", "art");

function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = join(dir, e.name);
    if (e.isDirectory()) return sources(p);
    return /\.tsx?$/.test(e.name) ? [p] : [];
  });
}

/** Names of the art entries the app source uses as `name="..."` or `ART["..."]`. */
function usedArt(): ArtName[] {
  const used = new Set<ArtName>();
  for (const file of sources(join(ROOT, "src"))) {
    for (const m of readFileSync(file, "utf8").matchAll(/(?:name=|ART\[\s*)"([^"]+)"/g)) {
      if (m[1] !== undefined && m[1] in ART) used.add(m[1] as ArtName);
    }
  }
  return [...used].sort();
}

function pngSize(b: Buffer) {
  return { width: b.readUInt32BE(16), height: b.readUInt32BE(20) };
}

function webpSize(b: Buffer) {
  return { width: b.readUInt16LE(26) & 0x3fff, height: b.readUInt16LE(28) & 0x3fff };
}

/** Files under /art/ that the layout names as favicons (the header now uses its own header-mark). */
function iconFiles(): string[] {
  const layout = readFileSync(join(ROOT, "src", "app", "layout.tsx"), "utf8");
  return [...layout.matchAll(/\/art\/([\w.-]+\.png)/g)].map((m) => m[1] as string).sort();
}

describe("art_files_exist_and_are_used", () => {
  const used = usedArt();

  it("uses both 256 px logo marks as favicons, and ships the header marks", () => {
    expect(iconFiles()).toEqual(["logo-mark-256.png", "logo-mark-ink-256.png"]);
    expect(existsSync(join(ROOT, "public", "header-mark.png"))).toBe(true);
    expect(existsSync(join(ROOT, "public", "header-mark-ink.png"))).toBe(true);
  });

  it("has every used file in public/art with the size in the manifest", () => {
    for (const name of used) {
      const entry = ART[name];
      const path = join(ART_DIR, entry.file);
      expect(existsSync(path), entry.file).toBe(true);
      const bytes = readFileSync(path);
      const size = entry.file.endsWith(".png") ? pngSize(bytes) : webpSize(bytes);
      expect(size, entry.file).toEqual({ width: entry.width, height: entry.height });
    }
  });

  it("has no file in public/art that the app does not use", () => {
    const files = readdirSync(ART_DIR).sort();
    // pumpkins/ holds the shared footer's art, checked by the console kit's footer tests
    expect(files).toEqual([...used.map((n) => ART[n].file), ...iconFiles(), "pumpkins"].sort());
  });
});
