// @vitest-environment jsdom
// proves D7.6, D7.7, D7.8
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ThemeSwitch } from "../src/theme/ThemeSwitch.js";
import { THEME_KEY, themeBootScript } from "../src/theme/boot.js";
import { readTheme, writeTheme } from "../src/theme/storage.js";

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
    const { getByText } = render(<ThemeSwitch />);
    expect(() => fireEvent.click(getByText("dark"))).not.toThrow();
    expect(document.documentElement.dataset.theme).toBe("dark");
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

  it("switch marks the current choice pressed and stores it", () => {
    localStorage.setItem(THEME_KEY, "light");
    const { getByText } = render(<ThemeSwitch />);
    expect(getByText("light").getAttribute("aria-pressed")).toBe("true");
    fireEvent.click(getByText("dark"));
    expect(localStorage.getItem(THEME_KEY)).toBe("dark");
    expect(getByText("dark").getAttribute("aria-pressed")).toBe("true");
    expect(getByText("light").getAttribute("aria-pressed")).toBe("false");
    localStorage.clear();
  });
});
