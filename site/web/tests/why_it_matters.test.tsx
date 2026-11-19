// The "Why it matters" section: three real incidents, each with a primary source link.
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { WhyItMatters } from "../src/components/WhyItMatters.js";

const SOURCES = [
  "https://fortune.com/2025/07/23/ai-coding-tool-replit-wiped-database-called-it-a-catastrophic-failure/",
  "https://www.judiciary.uk/wp-content/uploads/2019/12/bates-v-post-office-judgment.pdf",
  "https://www.acfe.com/en-us/-/media/files/acfe/pdfs/rttn/2026/2026-report-to-the-nations.pdf",
];

describe("why it matters", () => {
  const html = renderToStaticMarkup(<WhyItMatters />);

  it("renders three items, each with its source as a link", () => {
    expect(html).toContain("<h2>Why it matters</h2>");
    expect(html.match(/<li>/g)).toHaveLength(3);
    for (const url of SOURCES) expect(html).toContain(`<a href="${url}">Source</a>`);
  });

  it("never claims the record stops a change", () => {
    expect(html).not.toMatch(/prevent|immutable|tamper-proof/i);
  });

  it("is on the home page", async () => {
    const { default: Page } = await import("../src/app/page.js");
    expect(renderToStaticMarkup(<Page />)).toContain('id="why-it-matters"');
  });
});
