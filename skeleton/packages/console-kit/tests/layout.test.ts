// proves H21.1, H21.2, H21.3, H21.4, H21.5, H21.9
import { describe, expect, it } from "vitest";
import { baseCss } from "../src/css/base.js";
import { headerCss } from "../src/css/header.js";
import { layoutCss } from "../src/css/layout.js";
import { shapesCss } from "../src/css/shapes.js";
import { light } from "../src/tokens.js";
import { mediaRuleBody, ruleBody } from "./support/css.js";

const REM = 16;

function toPx(v: string): number {
  const m = /^([\d.]+)(rem|px)$/.exec(v);
  if (!m?.[1]) throw new Error(`not a length: ${v}`);
  return Number(m[1]) * (m[2] === "rem" ? REM : 1);
}

/** Resolve `0`, `var(--space-N)` and `calc(a + b ...)` of those to pixels. */
function resolve(value: string): number {
  const v = value.trim();
  if (v === "0") return 0;
  const tok = /^var\(--space-([1-5])\)$/.exec(v);
  if (tok?.[1]) return toPx(light.space[tok[1] as "1"]);
  const calc = /^calc\((.+)\)$/.exec(v);
  if (calc?.[1]) {
    return calc[1]
      .split("+")
      .map((p) => resolve(p))
      .reduce((a, b) => a + b, 0);
  }
  throw new Error(`not a space token value: ${v}`);
}

/** The top value of a `padding` shorthand (first of up to four values). */
function paddingTop(rule: string): string {
  const m = /(?:^|;)padding:([^;]+)/.exec(rule);
  if (!m?.[1]) throw new Error("no padding");
  const first = /^(var\([^)]*\)|calc\((?:[^()]|\([^)]*\))*\)|\S+)/.exec(m[1].trim());
  return first?.[1] ?? "";
}

const SPACING = /(?:^|[;{\s])((?:padding|margin|gap|row-gap|column-gap)(?:-[a-z]+)?):([^;}]+)/g;

/** Every spacing value (split into parts) in a stylesheet or rule body. */
function spacingValues(css: string): { prop: string; part: string }[] {
  const out: { prop: string; part: string }[] = [];
  for (const m of css.matchAll(SPACING)) {
    const prop = m[1] ?? "";
    const value = (m[2] ?? "").trim();
    const parts = value.match(/calc\((?:[^()]|\([^)]*\))*\)|var\([^)]*\)|\S+/g) ?? [];
    for (const part of parts) out.push({ prop, part });
  }
  return out;
}

const OK = /^(0|auto|var\(--space-[1-5]\)|calc\((?:var\(--space-[1-5]\)|[-+*\s\d.])+\))$/;

describe("Kit layout CSS (H21)", () => {
  it("header_is_flush_to_viewport", () => {
    const root = ruleBody(baseCss, ".kk-root");
    expect(root).not.toMatch(/(?:^|;)(padding|margin)/);
    const header = ruleBody(headerCss, ".kk-header");
    expect(header).toMatch(/(?:^|;)top:0(?:;|$)/);
    expect(header).not.toMatch(/(?:^|;)(margin|left|right|inset)[-a-z]*:/);
    expect(header).not.toMatch(/(?:^|;)(max-)?width:/);
    expect(header).toMatch(/border-bottom:/);
    const main = ruleBody(baseCss, ".kk-main");
    expect(main).toMatch(/padding:var\(--space-\d\)/);
  });

  it("section_gaps_use_only_space_tokens", () => {
    const rules = [layoutCss, ruleBody(shapesCss, ".kk-card"), ruleBody(baseCss, ".kk-main")];
    const bad = rules
      .flatMap(spacingValues)
      .filter((v) => !OK.test(v.part))
      .map((v) => `${v.prop}:${v.part}`);
    expect(bad).toEqual([]);
    expect(spacingValues(ruleBody(shapesCss, ".kk-card")).length).toBeGreaterThan(0);
  });

  const mainTop = () => resolve(paddingTop(ruleBody(baseCss, ".kk-main")));

  it("header_to_hero_gap_at_least_32_on_phones", () => {
    const heroTop = resolve(paddingTop(ruleBody(layoutCss, ".kk-hero")));
    expect(mainTop() + heroTop).toBeGreaterThanOrEqual(32);
  });

  it("header_to_hero_gap_at_least_64_on_desktop", () => {
    const desktop = paddingTop(mediaRuleBody(layoutCss, "(min-width:900px)", ".kk-hero"));
    expect(mainTop() + resolve(desktop)).toBeGreaterThanOrEqual(64);
  });
});
