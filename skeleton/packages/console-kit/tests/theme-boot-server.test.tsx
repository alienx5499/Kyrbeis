// @vitest-environment node
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ThemeBootScript, themeBootScript } from "../src/index.js";

describe("ThemeBootScript on the server", () => {
  it("is executable JavaScript holding the constant boot script", () => {
    const html = renderToStaticMarkup(<ThemeBootScript />);
    expect(html).toContain('type="text/javascript"');
    expect(html).toContain(`>${themeBootScript}</script>`);
    expect(html.startsWith("<script")).toBe(true);
  });
});
