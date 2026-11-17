// proves D13.2, D13.3, D13.4, D13.5, D13.9, D16.2, D15.5, H13.2
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";

const AW = "NEXT_PUBLIC_AGENT_WITNESS_URL";
const IT = "NEXT_PUBLIC_INVOICE_TRAIL_URL";

async function render(env: { aw?: string; it?: string }) {
  vi.resetModules();
  if (env.aw === undefined) vi.stubEnv(AW, undefined as unknown as string);
  else vi.stubEnv(AW, env.aw);
  if (env.it === undefined) vi.stubEnv(IT, undefined as unknown as string);
  else vi.stubEnv(IT, env.it);
  const { default: Page } = await import("../src/app/page.js");
  return renderToStaticMarkup(<Page />);
}

afterEach(() => vi.unstubAllEnvs());

describe("site_home", () => {
  it("shows the hero h1, paragraph, Plate and the danger button", async () => {
    const html = await render({ aw: "https://aw.example", it: "https://it.example" });
    expect(html).toContain("<h1>A record nobody can quietly rewrite.</h1>");
    expect(html).toMatch(/once a seal is confirmed/i);
    expect(html).not.toMatch(/prevent/i);
    expect(html).toContain("kk-plate");
    expect(html).toContain("hero.webp");
    expect(html).toMatch(/<a[^>]*href="\/witness\/dba"[^>]*kk-btn-danger[^>]*>Be the DBA<\/a>/);
  });

  it("shows two cards with a Plate, one line and a link each", async () => {
    const html = await render({ aw: "https://aw.example", it: "https://it.example" });
    expect(html.match(/class="kk-card"/g)).toHaveLength(2);
    expect(html).toContain("agent-witness.webp");
    expect(html).toContain("invoice-trail.webp");
    expect(html).toContain('href="/witness"');
    expect(html).toContain('href="/invoices"');
  });

  it("shows how it works with three numbered steps", async () => {
    const html = await render({});
    expect(html).toContain("how-it-works.webp");
    expect(html.match(/class="kk-step"/g)).toHaveLength(3);
    const steps = [...html.matchAll(/<li[^>]*>.*?<\/li>/gs)].map((m) => m[0]).join(" ");
    expect(steps).toMatch(/Write/);
    expect(steps).toMatch(/Seal to Bitcoin/);
    expect(steps).toMatch(/Verify in your browser/);
  });

  it("has an empty decor slot and no em dash", async () => {
    const html = await render({});
    expect(html).toContain('<div class="kk-hero-decor"></div>');
    expect(html).not.toContain("\u2014");
  });
});
