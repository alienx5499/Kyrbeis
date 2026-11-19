import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ThemeBootScript } from "../src/index.js";

describe("ThemeBootScript in the browser", () => {
  it("is inert text/plain, so React never runs or warns about it", () => {
    const { container } = render(<ThemeBootScript />);
    const script = container.querySelector("script");
    expect(script?.getAttribute("type")).toBe("text/plain");
    expect(script?.textContent).toContain("kyrbeis-theme");
  });
});
