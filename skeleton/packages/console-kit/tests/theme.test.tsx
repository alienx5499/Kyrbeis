// @vitest-environment jsdom
// proves D7.6, D7.7, D7.8
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { THEME_KEY, themeBootScript } from "../src/theme/boot.js";
import { readTheme, writeTheme } from "../src/theme/storage.js";
import { ThemeSwitch } from "../src/theme/ThemeSwitch.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  delete document.documentElement.dataset.theme;
});

const blocked = {
  getItem: () => {
    throw new Error("blocked");
  },
  setItem: () => {
    throw new Error("blocked");
  },
};

function runBoot() {
  new Function(themeBootScript)();
}

describe("theme storage and boot script", () => {
  it("uses the kyrbeis-theme key", () => {
    expect(THEME_KEY).toBe("kyrbeis-theme");
  });

  it("theme_switch_survives_blocked_storage", () => {
    vi.stubGlobal("localStorage", blocked);
    expect(readTheme()).toBe("system");
    expect(() => writeTheme("dark")).not.toThrow();
    expect(() => runBoot()).not.toThrow();
    expect(document.documentElement.dataset.theme).toBe("system");
    const { getByRole } = render(<ThemeSwitch />);
    // blocked storage reads as system, so one click goes to light
    expect(() => fireEvent.click(getByRole("button"))).not.toThrow();
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("accepts only light, dark and system", () => {
    for (const ok of ["light", "dark", "system"]) {
      localStorage.setItem(THEME_KEY, ok);
      expect(readTheme()).toBe(ok);
      runBoot();
      expect(document.documentElement.dataset.theme).toBe(ok);
    }
    localStorage.setItem(THEME_KEY, "neon");
    expect(readTheme()).toBe("system");
    runBoot();
    expect(document.documentElement.dataset.theme).toBe("system");
    localStorage.clear();
  });

  it("switch shows the current choice in its name and stores the next one", () => {
    localStorage.setItem(THEME_KEY, "light");
    const { getByRole } = render(<ThemeSwitch />);
    const button = getByRole("button");
    expect(button.getAttribute("aria-label")).toBe("Theme: light. Switch to dark");
    fireEvent.click(button);
    expect(localStorage.getItem(THEME_KEY)).toBe("dark");
    expect(button.getAttribute("aria-label")).toBe("Theme: dark. Switch to auto");
    localStorage.clear();
  });
});
