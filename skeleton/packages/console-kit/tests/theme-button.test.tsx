// @vitest-environment jsdom
// proves N9.1, N9.2, N9.3, N9.4
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { THEME_KEY } from "../src/theme/boot.js";
import { ThemeSwitch } from "../src/theme/ThemeSwitch.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  localStorage.clear();
  delete document.documentElement.dataset.theme;
});

const systemIs = (dark: boolean) =>
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: dark && query.includes("dark"),
    media: query,
    addEventListener: () => {},
    removeEventListener: () => {},
  }));

describe("theme button", () => {
  it("is one button that names the theme it switches to", () => {
    systemIs(false);
    const { getAllByRole } = render(<ThemeSwitch />);
    const buttons = getAllByRole("button");
    expect(buttons).toHaveLength(1);
    expect(buttons[0]?.getAttribute("aria-label")).toBe("Switch to night theme");
  });

  it("follows the system on a first visit and stores nothing", () => {
    systemIs(true);
    const { getByRole } = render(<ThemeSwitch />);
    expect(getByRole("button").getAttribute("aria-label")).toBe("Switch to day theme");
    expect(localStorage.getItem(THEME_KEY)).toBeNull();
  });

  it("flips day and night on each click and saves the choice", () => {
    systemIs(true);
    const { getByRole } = render(<ThemeSwitch />);
    const button = getByRole("button");
    fireEvent.click(button);
    expect(localStorage.getItem(THEME_KEY)).toBe("light");
    expect(document.documentElement.dataset.theme).toBe("light");
    fireEvent.click(button);
    expect(localStorage.getItem(THEME_KEY)).toBe("dark");
    expect(button.getAttribute("aria-label")).toBe("Switch to day theme");
  });

  it("restores a saved choice over the system", () => {
    systemIs(false);
    localStorage.setItem(THEME_KEY, "dark");
    const { getByRole } = render(<ThemeSwitch />);
    expect(getByRole("button").getAttribute("aria-label")).toBe("Switch to day theme");
  });

  it("theme_storage_key_unchanged", () => {
    expect(THEME_KEY).toBe("kyrbeis-theme");
  });
});
