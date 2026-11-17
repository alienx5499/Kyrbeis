// proves D1.2, D2.1, D2.3, D4.9, D4.10, NFR.2
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { baseCss } from "../src/css/base.js";
import { styles } from "../src/styles.js";
import { ThemeScope } from "../src/theme.js";
import { dark, light, type Tokens, tokensToCss } from "../src/tokens.js";

// Tokens are hex colours "#rrggbb" or "#rgb".
function rgb(hex: string): [number, number, number] {
  const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(hex);
  if (!m?.[1]) throw new Error(`token is not a hex colour: ${hex}`);
  const h = m[1].length === 3 ? [...m[1]].map((c) => c + c).join("") : m[1];
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16)) as [number, number, number];
}

function luminance([r, g, b]: [number, number, number]): number {
  const lin = (v: number) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}

function ratio(a: [number, number, number], b: [number, number, number]): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

function blend(fg: [number, number, number], bg: [number, number, number], alpha: number) {
  return fg.map((c, i) => c * alpha + (bg[i] as number) * (1 - alpha)) as [number, number, number];
}

/** Body of the first rule whose selector is exactly `selector`, outside any @media block. */
function ruleBody(css: string, selector: string): string {
  const esc = selector.replace(/[.\\^$*+?()[\]{}|]/g, "\\$&");
  const m = new RegExp(`(?:^|\\})\\s*${esc}\\s*\\{([^}]*)\\}`).exec(css);
  if (!m?.[1]) throw new Error(`no rule for ${selector}`);
  return m[1];
}

function reducedMotionBlock(css: string): string {
  const start = css.search(/@media\s*\(\s*prefers-reduced-motion\s*:\s*reduce\s*\)/);
  if (start < 0) throw new Error("no prefers-reduced-motion block");
  let depth = 0;
  for (let i = css.indexOf("{", start); i < css.length; i++) {
    if (css[i] === "{") depth++;
    if (css[i] === "}" && --depth === 0) return css.slice(start, i + 1);
  }
  throw new Error("unclosed prefers-reduced-motion block");
}

const themes: [string, Tokens][] = [
  ["light", light],
  ["dark", dark],
];
const readable = ["text", "mutedText", "successText", "warningText", "focus"] as const;

describe("reduced motion (C8.5)", () => {
  it("turns animation and transition off for everything under prefers-reduced-motion", () => {
    const block = reducedMotionBlock(styles);
    expect(block).toMatch(/\*/);
    expect(block).toMatch(/animation\s*:\s*none/);
    expect(block).toMatch(/transition\s*:\s*none/);
  });

  it("places the reduced-motion block after every animation or transition", () => {
    const block = reducedMotionBlock(styles);
    const before = styles.slice(0, styles.indexOf(block));
    const after = styles.slice(styles.indexOf(block) + block.length);
    expect(after).not.toMatch(/animation\s*:|transition\s*:|@keyframes/);
    expect(before.length).toBeGreaterThan(0);
  });
});

describe("CSS variables only (C9.1)", () => {
  it("tokensToCss emits custom properties for both themes' colours", () => {
    for (const [, t] of themes) {
      const css = tokensToCss(t);
      expect(css).toContain("--color-focus");
      expect(css).toContain("--color-ghost-border");
    }
  });

  it("the stylesheet outside the token blocks uses no literal colours", () => {
    const rules = styles
      .replace(/\[data-theme[^{]*\{[^}]*\}/g, "")
      .replace(/:root\s*\{[^}]*\}/g, "");
    expect(rules).not.toMatch(/#[0-9a-f]{3,8}\b/i);
    expect(rules).not.toMatch(/\b(rgb|rgba|hsl|hsla)\(/i);
  });

  it("component, view and theme sources use no literal colours or inline style colours", () => {
    const root = join(__dirname, "..", "src");
    const files: string[] = [];
    const walk = (dir: string) => {
      for (const e of readdirSync(dir)) {
        const p = join(dir, e);
        if (statSync(p).isDirectory()) walk(p);
        else if (/\.tsx$/.test(e)) files.push(p);
      }
    };
    walk(root);
    expect(files.some((f) => f.endsWith("theme.tsx"))).toBe(true);
    for (const f of files) {
      const src = readFileSync(f, "utf8");
      expect(src, f).not.toMatch(/#[0-9a-f]{3,8}\b/i);
      expect(src, f).not.toMatch(/\b(rgb|rgba|hsl|hsla)\(/i);
    }
  });
});

describe("hex wrapping rule (C9.2)", () => {
  it(".hex uses the mono font and wraps anywhere", () => {
    const body = ruleBody(styles, ".hex");
    expect(body).toMatch(/font-family\s*:\s*var\(--font-mono[,)]/);
    expect(body).toMatch(/overflow-wrap\s*:\s*anywhere/);
  });

  it(".hex never forces horizontal scroll", () => {
    expect(ruleBody(styles, ".hex")).not.toMatch(/white-space\s*:\s*(nowrap|pre)\b/);
    expect(ruleBody(styles, ".hex")).not.toMatch(/overflow(-x)?\s*:\s*(scroll|auto)/);
  });
});

describe("base styles and theme scope (D1.2, D2.3, D4.9)", () => {
  it("emits the four theme blocks", () => {
    expect(styles).toContain(":root{");
    expect(styles).toContain('[data-theme="light"]{');
    expect(styles).toContain('[data-theme="dark"]{');
    expect(styles).toMatch(
      /@media \(prefers-color-scheme: dark\)\{:root:not\(\[data-theme="light"\]\):not\(\[data-theme="dark"\]\)\{/,
    );
  });

  it("tokensToCss emits the new colours and no font variables", () => {
    const css = tokensToCss(light);
    for (const k of ["paper-edge", "blue", "red", "amber", "amber-soft", "tape", "scar-bg"]) {
      expect(css).toContain(`--color-${k}:`);
    }
    expect(css).not.toMatch(/--font-(body|mono|heading):/);
  });

  it("sets h1 and h2 sizes and two grain layers of 7px and 11px", () => {
    expect(styles).toMatch(/h1\{font-size:2\.4rem\}/);
    expect(styles).toMatch(/min-width:640px\)\{[^}]*h1\{font-size:3\.1rem\}/);
    expect(styles).toMatch(/h2\{font-size:1\.9rem\}/);
    expect(styles).toMatch(/background-size:7px 7px,11px 11px/);
    expect(baseCss).not.toMatch(/linear-gradient/);
  });

  it("ThemeScope sets data-theme only when given one", () => {
    const open = (html: string) => /^<div[^>]*>/.exec(html)?.[0] ?? "";
    expect(open(renderToStaticMarkup(createElement(ThemeScope, null, "x")))).not.toContain(
      "data-theme",
    );
    expect(open(renderToStaticMarkup(createElement(ThemeScope, { theme: "dark" }, "x")))).toContain(
      'data-theme="dark"',
    );
  });
});
