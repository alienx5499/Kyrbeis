// proves D2.2, NFR.4, NFR.5
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import RootLayout from "../src/app/layout.js";
import { fontCalls } from "./support/next-font.js";

describe("fonts_loaded_as_variables", () => {
  const html = renderToStaticMarkup(
    <RootLayout>
      <p>page</p>
    </RootLayout>,
  );
  const htmlTag = /<html[^>]*>/.exec(html)?.[0] ?? "";

  it("puts the three font variable classes on <html>", () => {
    expect(htmlTag).toContain("stub-var--font-heading");
    expect(htmlTag).toContain("stub-var--font-body");
    expect(htmlTag).toContain("stub-var--font-mono");
  });

  it("loads Caveat Brush, Kalam and IBM Plex Mono with display swap", () => {
    expect(Object.keys(fontCalls).sort()).toEqual(["Caveat_Brush", "IBM_Plex_Mono", "Kalam"]);
    for (const options of Object.values(fontCalls)) {
      expect(options.display).toBe("swap");
      expect(options.subsets).toEqual(["latin"]);
    }
    expect(fontCalls["Caveat_Brush"]?.variable).toBe("--font-heading");
    expect(fontCalls["Kalam"]?.variable).toBe("--font-body");
    expect(fontCalls["IBM_Plex_Mono"]?.variable).toBe("--font-mono");
  });
});
