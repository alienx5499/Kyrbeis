// @vitest-environment jsdom
// proves N5.1, N5.2, N5.3
import { dark, ThemeScope } from "@kyrbeis/console-kit";
import { cleanup, render } from "@testing-library/react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SessionChips } from "../src/components/home/SessionChips.js";
import { useHome } from "../src/components/home/useHome.js";
import type { HomeData } from "../src/lib/home.js";
import { chipLabel, type SessionChip } from "../src/lib/sessions.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const LABEL = "15 Nov 13:09-14:02 \u00b7 1,000 actions";

const session = (n: number): SessionChip => ({
  id: `s${n}`,
  startedAt: `2026-11-${String(n).padStart(2, "0")}T13:09:00Z`,
  stoppedAt: `2026-11-${String(n).padStart(2, "0")}T14:02:00Z`,
  mark: "sealed",
  actionIds: Array.from({ length: 1000 }, (_, i) => `a${n}-${i}`),
});

describe("chip_label_shows_own_range_and_count", () => {
  it("formats the range and the count in UTC", () => {
    // proves N5.1
    expect(chipLabel("2026-11-15T13:09:00Z", "2026-11-15T14:02:00Z", 1000)).toBe(LABEL);
    // a session that runs past midnight names its end day too
    expect(chipLabel("2026-11-16T17:07:00Z", "2026-11-17T07:14:00Z", 1000)).toBe(
      "16 Nov 17:07 to 17 Nov 07:14 \u00b7 1,000 actions",
    );
  });

  it("renders the label inside the chip", () => {
    // proves N5.1
    const html = renderToStaticMarkup(
      <SessionChips
        chips={[session(15)]}
        selectedId="s15"
        hasOlder={false}
        onSelect={() => {}}
        onOlder={() => {}}
      />,
    );
    expect(html).toContain(LABEL);
  });
});

type Rgb = [number, number, number];
const rgb = (hex: string): Rgb => {
  const m = /^#([0-9a-f]{6})$/i.exec(hex);
  if (!m?.[1]) throw new Error(`not a #rrggbb colour: ${hex}`);
  const n = Number.parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
};
const lum = ([r, g, b]: Rgb): number => {
  const lin = (v: number) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
};
const ratio = (a: Rgb, b: Rgb): number => {
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
};

/** The colour the pressed chip's label text ends up with: the last rule that sets `color` on it wins. */
function pressedTextToken(css: string, kind: string): string {
  const rules = [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)];
  let token = "";
  for (const [, sel = "", body = ""] of rules) {
    const color = /(?:^|;)color:var\(--color-([a-z-]+)\)/.exec(body)?.[1];
    if (color === undefined) continue;
    const mark = new RegExp(`\\.kk-mark-${kind}\\b`);
    const sealedMark = mark.test(sel);
    const inPressedChip = /\.kk-chip\[aria-pressed="true"\]/.test(sel) && mark.test(sel);
    if (sealedMark && (inPressedChip || !/\.kk-chip/.test(sel))) token = color;
  }
  return token;
}

describe("selected_chip_contrast_dark", () => {
  it.each(["sealed", "waiting", "tampered"])(
    "shows dark %s text on the amber of a selected chip in the dark theme",
    (kind) => {
      // proves N5.2
      const html = renderToStaticMarkup(<ThemeScope theme="dark" />);
      const css = /<style>([\s\S]*)<\/style>/.exec(html)?.[1] ?? "";
      const token = pressedTextToken(css, kind).replace(/-([a-z])/g, (_, c: string) =>
        c.toUpperCase(),
      );
      const text = (dark.color as Record<string, string>)[token] ?? "";
      expect(ratio(rgb(text), rgb(dark.color.amber))).toBeGreaterThanOrEqual(4.5);
    },
  );
});

const data = (): HomeData => ({
  stats: { sessions: 10, actions: 10000, capped: false, lastBlock: null },
  chips: Array.from({ length: 10 }, (_, i) => session(10 - i)),
  olderIds: [],
  selected: null,
  detail: null,
});

function Probe() {
  const h = useHome(data());
  return (
    <SessionChips
      chips={h.chips}
      selectedId={h.selectedId}
      hasOlder={h.olderIds.length > 0}
      onSelect={h.selectSession}
      onOlder={h.showOlder}
    />
  );
}

describe("phone_shows_four_chips", () => {
  it("shows four chips and a show older button at 640px or less", () => {
    // proves N5.3
    vi.stubGlobal("matchMedia", (query: string) => ({
      matches: query.includes("max-width: 640px"),
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    }));
    const { container, getByRole } = render(<Probe />);
    expect(container.querySelectorAll(".kk-chip")).toHaveLength(4);
    expect(getByRole("button", { name: "show older" })).toBeTruthy();
  });
});
