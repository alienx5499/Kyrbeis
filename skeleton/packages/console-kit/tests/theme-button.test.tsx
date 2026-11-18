// @vitest-environment jsdom
// proves N9.1, N9.2, N9.3, N9.4
import { cleanup, fireEvent, render } from "@testing-library/react";
import fc from "fast-check";
import { afterEach, describe, expect, it } from "vitest";
import { THEME_KEY } from "../src/theme/boot.js";
import { nextTheme, themeLabel } from "../src/theme/cycle.js";
import { ThemeSwitch } from "../src/theme/ThemeSwitch.js";

afterEach(() => {
  cleanup();
  localStorage.clear();
  delete document.documentElement.dataset.theme;
});

const THEMES = ["light", "dark", "system"] as const;

describe("theme button", () => {
  it("theme_button_cycles_three_states", () => {
    localStorage.setItem(THEME_KEY, "light");
    const { getAllByRole } = render(<ThemeSwitch />);
    const buttons = getAllByRole("button");
    expect(buttons).toHaveLength(1);
    const button = buttons[0] as HTMLElement;
    fireEvent.click(button);
    expect(localStorage.getItem(THEME_KEY)).toBe("dark");
    fireEvent.click(button);
    expect(localStorage.getItem(THEME_KEY)).toBe("system");
    fireEvent.click(button);
    expect(localStorage.getItem(THEME_KEY)).toBe("light");
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("theme_button_accessible_name", () => {
    localStorage.setItem(THEME_KEY, "dark");
    const { getByRole } = render(<ThemeSwitch />);
    const button = getByRole("button");
    expect(button.getAttribute("aria-label")).toBe("Theme: dark. Switch to auto");
    expect(button.getAttribute("title")).toBe("Theme: dark. Switch to auto");
  });

  it("theme_storage_key_unchanged", () => {
    expect(THEME_KEY).toBe("kyrbeis-theme");
    localStorage.setItem(THEME_KEY, "dark");
    const { getByRole } = render(<ThemeSwitch />);
    fireEvent.click(getByRole("button"));
    expect(localStorage.getItem("kyrbeis-theme")).toBe("system");
  });

  it("Property 2: the cycle returns to start after three steps", () => {
    // proves N9.2
    fc.assert(
      fc.property(fc.constantFrom(...THEMES), (theme) => {
        const one = nextTheme(theme);
        const two = nextTheme(one);
        expect(nextTheme(two)).toBe(theme);
        expect(one).not.toBe(theme);
        expect(two).not.toBe(theme);
        const label = themeLabel(theme);
        const shown = (name: string) => (name === "system" ? "auto" : name);
        expect(label).toContain(shown(theme));
        expect(label).toContain(shown(one));
      }),
      { numRuns: 256 },
    );
  });
});
