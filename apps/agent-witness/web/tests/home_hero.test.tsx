// proves D8.1, D8.2, D8.3, D16.2, D15.5, D15.6
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { Hero } from "../src/components/home/Hero.js";
import type { HomeStats } from "../src/lib/home.js";

const STATS: HomeStats = { sessions: 12, actions: 345, capped: false, lastBlock: 900123 };
const render = (stats: HomeStats = STATS, decor?: React.ReactNode) =>
  renderToStaticMarkup(<Hero stats={stats} decor={decor} />);

describe("home_hero", () => {
  it("shows the h1 with the last three words in the sealed highlight", () => {
    const html = render();
    expect(html).toContain(
      '<h1>Every move your agent made, <span class="kk-mark-sealed">carved in stone.</span></h1>',
    );
  });

  it("shows the paragraph and the blue note", () => {
    const html = render();
    expect(html).toContain("writes down every tool a Kiro agent uses in this repository");
    expect(html).toContain("a ledger nobody can quietly rewrite");
    expect(html).toContain("seals it to Bitcoin");
    expect(html).toContain("once the seal is confirmed");
    expect(html).toContain(
      "Only tool names, repo paths and hashes are kept. Your code never leaves the machine.",
    );
  });

  it("shows three mono stats from HomeData.stats", () => {
    const html = render();
    const monos = [...html.matchAll(/<(?:dd|span|strong)[^>]*class="[^"]*\bmono\b[^"]*"[^>]*>([^<]*)</g)].map(
      (m) => m[1],
    );
    expect(monos).toEqual(["345", "12", "900123"]);
    expect(html).toContain("actions written down");
    expect(html).toContain("sessions");
    expect(html).toContain("last Bitcoin block");
  });

  it("says none yet when no block is confirmed", () => {
    expect(render({ ...STATS, lastBlock: null })).toContain("none yet");
  });

  it("labels the actions count when capped", () => {
    expect(render({ ...STATS, capped: true })).toContain("actions in the newest 10 sessions");
    expect(render()).not.toContain("actions in the newest 10 sessions");
  });

  it("shows the agent-witness Plate through next/image", () => {
    const html = decodeURIComponent(render());
    expect(html).toContain("kk-plate");
    expect(html).toContain("agent-witness.webp");
    expect(html).toContain('width="2560"');
    expect(html).toContain('height="1442"');
  });

  it("has an empty decor slot by default and renders a given one", () => {
    expect(render()).toContain('<div class="kk-hero-decor"></div>');
    expect(render(STATS, <i>x</i>)).toContain('<div class="kk-hero-decor"><i>x</i></div>');
  });

  it("uses no inline style and no em dash", () => {
    const html = render();
    expect(html.replace(/ style="color:transparent"/g, "")).not.toContain("style=");
    expect(html).not.toContain("\u2014");
  });
});
