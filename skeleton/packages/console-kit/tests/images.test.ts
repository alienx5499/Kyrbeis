// proves H14.1, H14.2, H14.3, H14.4
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { ART } from "../src/art.js";
import { PUMPKINS } from "../src/footer/FooterPumpkins.js";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "..");
const WEBS = ["apps/agent-witness/web", "apps/invoice-trail/web", "site/web"];

/** Reads the pixel size from a webp (VP8, VP8L, VP8X), png or jpg header. */
function pixelSize(file: string): { width: number; height: number } {
  const b = readFileSync(file);
  if (b.toString("ascii", 0, 4) === "RIFF" && b.toString("ascii", 8, 12) === "WEBP") {
    const kind = b.toString("ascii", 12, 16);
    if (kind === "VP8 ")
      return { width: b.readUInt16LE(26) & 0x3fff, height: b.readUInt16LE(28) & 0x3fff };
    if (kind === "VP8L") {
      const bits = b.readUInt32LE(21);
      return { width: (bits & 0x3fff) + 1, height: ((bits >> 14) & 0x3fff) + 1 };
    }
    return { width: b.readUIntLE(24, 3) + 1, height: b.readUIntLE(27, 3) + 1 };
  }
  if (b.readUInt32BE(0) === 0x89504e47)
    return { width: b.readUInt32BE(16), height: b.readUInt32BE(20) };
  if (b[0] === 0xff && b[1] === 0xd8) {
    let i = 2;
    while (i < b.length) {
      const marker = b[i + 1] as number;
      if (
        marker >= 0xc0 &&
        marker <= 0xcf &&
        marker !== 0xc4 &&
        marker !== 0xc8 &&
        marker !== 0xcc
      ) {
        return { width: b.readUInt16BE(i + 7), height: b.readUInt16BE(i + 5) };
      }
      i += 2 + b.readUInt16BE(i + 2);
    }
  }
  throw new Error(`unknown image format: ${file}`);
}

function sources(dir: string): string[] {
  const out: string[] = [];
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    if (e.name === "node_modules" || e.name === ".next") continue;
    const full = join(dir, e.name);
    if (e.isDirectory()) out.push(...sources(full));
    else if (/\.tsx?$/.test(e.name)) out.push(full);
  }
  return out;
}

describe("images_have_sizes_and_quality", () => {
  const byFile = new Map<string, { width: number; height: number }>([
    ...Object.values(ART).map((a) => [a.file, a] as const),
    ...PUMPKINS.flatMap((p) =>
      ["dark", "hole", "lit"].map((k) => [`pumpkins/pk${p.n}-${k}.png`, p] as const),
    ),
  ]);

  it.each(WEBS)("%s: every art file matches the manifest pixel size", (web) => {
    const dir = join(ROOT, web, "public", "art");
    const files = readdirSync(dir, { recursive: true, encoding: "utf8" }).filter((f) =>
      /\.\w+$/.test(f),
    );
    expect(files.length).toBeGreaterThan(0);
    for (const f of files) {
      const entry = byFile.get(f);
      expect(entry, `${web}: ${f} is not in the ART manifest`).toBeDefined();
      expect(pixelSize(join(dir, f)), `${web}: ${f}`).toEqual({
        width: entry?.width,
        height: entry?.height,
      });
    }
  });

  it.each(WEBS)("%s: images.qualities is [75, 95]", (web) => {
    const text = readFileSync(join(ROOT, web, "next.config.ts"), "utf8");
    expect(text).toMatch(/images:\s*\{\s*qualities:\s*\[75,\s*95\]\s*\}/);
  });

  it.each(WEBS)("%s: ArtImage uses quality 95", (web) => {
    const text = readFileSync(join(ROOT, web, "src/components/ArtImage.tsx"), "utf8");
    expect(text).toContain("quality={95}");
    expect(text).not.toMatch(/quality=\{(?!95\})/);
  });

  it.each(WEBS)("%s: every ArtImage and Image usage passes sizes", (web) => {
    for (const file of sources(join(ROOT, web, "src"))) {
      const text = readFileSync(file, "utf8");
      for (const m of text.matchAll(/<(ArtImage|Image)\b([^>]*?)\/?>/gs)) {
        expect(m[2], `${file}: <${m[1]}> without sizes`).toMatch(/\bsizes=/);
      }
    }
  });
});
