// proves D1.1, D1.3, D1.4, D1.5
import { describe, expect, it } from "vitest";
import { styles } from "../src/styles.js";
import { dark, light, type Tokens } from "../src/tokens.js";
import { must } from "./must.js";

type Rgb = [number, number, number];

function rgb(hex: string): Rgb {
  const m = /^#([0-9a-f]{6})$/i.exec(hex);
  if (!m?.[1]) throw new Error(`not a #rrggbb colour: ${hex}`);
  return [0, 2, 4].map((i) => parseInt((m[1] as string).slice(i, i + 2), 16)) as Rgb;
}

function luminance(c: Rgb): number {
  const lin = (v: number) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]);
}

function ratio(a: Rgb, b: Rgb): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

/** Composite a "rgba(r,g,b,a)" token over an opaque ground. */
function over(rgba: string, ground: Rgb): Rgb {
  const m = /^rgba\((\d+),\s*(\d+),\s*(\d+),\s*([0-9.]+)\)$/.exec(rgba);
  if (!m) throw new Error(`not an rgba colour: ${rgba}`);
  const a = Number(m[4]);
  return [1, 2, 3].map((i) => Number(m[i]) * a + must(ground[i - 1]) * (1 - a)) as Rgb;
}

const themes: [string, Tokens][] = [
  ["light", light],
  ["dark", dark],
];

describe("red_text_token_is_used_for_red_text", () => {
  const rule = (sel: string) => {
    const m = new RegExp(`${sel.replace(/\./g, "\\.")}\\{([^}]*)\\}`).exec(styles);
    if (!m) throw new Error(`no rule for ${sel}`);
    return m[1] as string;
  };

  it("emits --color-red-text in every theme block", () => {
    expect(styles.match(/--color-red-text:#[0-9a-f]{6};/g)?.length).toBe(4);
  });

  for (const sel of [".kk-alarm-title", ".kk-hash-words", ".kk-root .kk-btn-danger"]) {
    it(`${sel} text uses --color-red-text and keeps --color-red for marks`, () => {
      expect(rule(sel)).toMatch(/(^|;)color:var\(--color-red-text\)/);
    });
  }

  it("the danger button keeps the red border and shadow", () => {
    expect(rule(".kk-root .kk-btn-danger")).toMatch(/border-color:var\(--color-red\)/);
  });
});

describe("tokens_meet_contrast", () => {
  it("ratio helper matches the WCAG extremes", () => {
    expect(ratio([0, 0, 0], [255, 255, 255])).toBeCloseTo(21, 5);
  });

  for (const [name, t] of themes) {
    const c = t.color;
    const grounds = { bg: c.bg, surface: c.surface } as const;

    for (const [gname, g] of Object.entries(grounds)) {
      for (const key of [
        "text",
        "mutedText",
        "blue",
        "focus",
        "successText",
        "warningText",
      ] as const) {
        it(`${name}: ${key} on ${gname} is at least 4.5:1 (body text)`, () => {
          expect(ratio(rgb(c[key]), rgb(g))).toBeGreaterThanOrEqual(4.5);
        });
      }
      for (const key of ["border", "supersededBorder", "red"] as const) {
        it(`${name}: ${key} on ${gname} is at least 3:1 (UI marks)`, () => {
          expect(ratio(rgb(c[key]), rgb(g))).toBeGreaterThanOrEqual(3);
        });
      }
      it(`${name}: ink on the amber-soft highlighter over ${gname} is at least 4.5:1`, () => {
        expect(ratio(rgb(c.text), over(c.amberSoft, rgb(g)))).toBeGreaterThanOrEqual(4.5);
      });
    }

    it(`${name}: ink and warning text on the scar background are at least 4.5:1, red at least 3:1`, () => {
      expect(ratio(rgb(c.text), rgb(c.scarBg))).toBeGreaterThanOrEqual(4.5);
      expect(ratio(rgb(c.warningText), rgb(c.scarBg))).toBeGreaterThanOrEqual(4.5);
      expect(ratio(rgb(c.red), rgb(c.scarBg))).toBeGreaterThanOrEqual(3);
    });

    // Red and blue TEXT (not marks) on every ground it can sit on, including the scar and the highlighter.
    const redText = c.redText;
    const textGrounds: [string, Rgb][] = [
      ["bg", rgb(c.bg)],
      ["surface", rgb(c.surface)],
      ["scarBg", rgb(c.scarBg)],
      ["amberSoft over bg", over(c.amberSoft, rgb(c.bg))],
      ["amberSoft over surface", over(c.amberSoft, rgb(c.surface))],
    ];
    for (const [gname, g] of textGrounds) {
      it(`${name}: red text on ${gname} is at least 4.5:1`, () => {
        expect(ratio(rgb(redText), g)).toBeGreaterThanOrEqual(4.5);
      });
      it(`${name}: blue text on ${gname} is at least 4.5:1`, () => {
        expect(ratio(rgb(c.blue), g)).toBeGreaterThanOrEqual(4.5);
      });
    }

    it(`${name}: text on amber (hovered chip) is at least 4.5:1 using ink or paper`, () => {
      const best = Math.max(ratio(rgb(c.text), rgb(c.amber)), ratio(rgb(c.bg), rgb(c.amber)));
      expect(best).toBeGreaterThanOrEqual(4.5);
    });

    it(`${name}: the set matches D1`, () => {
      const want =
        name === "light"
          ? {
              bg: "#e4e5e3",
              paperEdge: "#d3d5d3",
              surface: "#f4f5f4",
              text: "#14161c",
              mutedText: "#4a4d55",
              blue: "#2a55bd",
              red: "#b8322a",
              amber: "#f0c46e",
              amberSoft: "rgba(224,164,58,.28)",
              tape: "rgba(224,164,58,.55)",
              scarBg: "#f5e6e4",
              focus: "#2f5fd0",
              redText: "#a82c24",
            }
          : {
              bg: "#14161c",
              paperEdge: "#22252d",
              surface: "#1c1f26",
              text: "#ece6d6",
              mutedText: "#a9a49a",
              blue: "#8fb0ff",
              red: "#e0574d",
              amber: "#e0a43a",
              amberSoft: "rgba(224,164,58,.22)",
              tape: "rgba(224,164,58,.45)",
              scarBg: "#3a1f1d",
              focus: "#8fb0ff",
              redText: "#ff9a90",
            };
      expect(c).toMatchObject(want);
    });
  }
});
