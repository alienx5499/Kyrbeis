// @vitest-environment jsdom
// proves H15.11
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ThemeSwitch } from "../src/theme/ThemeSwitch.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  localStorage.clear();
  delete document.documentElement.dataset.theme;
});

function name(el: Element): string {
  return el.getAttribute("aria-label") ?? "";
}

function mountTwo() {
  const { container } = render(
    <div>
      <ThemeSwitch />
      <ThemeSwitch />
    </div>,
  );
  const [first, second] = Array.from(container.querySelectorAll("button.kk-theme-button"));
  if (!first || !second) throw new Error("expected two theme buttons");
  return { first, second };
}

describe("two_theme_switches_stay_in_sync (H15.11)", () => {
  it("mounts two single buttons with the kk-theme-button class", () => {
    const { first, second } = mountTwo();
    expect(first.tagName).toBe("BUTTON");
    expect(second.tagName).toBe("BUTTON");
  });

  it("clicking the first button moves the second to the same theme", () => {
    const { first, second } = mountTwo();
    fireEvent.click(first);
    expect(name(first)).toBe("Theme: light. Switch to dark");
    expect(name(second)).toBe(name(first));
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("works in both directions through the whole cycle", () => {
    const { first, second } = mountTwo();
    for (const [from, to] of [
      [first, "light"],
      [second, "dark"],
      [first, "auto"],
    ] as const) {
      fireEvent.click(from);
      expect(name(first)).toContain(`Theme: ${to}.`);
      expect(name(second)).toBe(name(first));
    }
  });

  it("stays in sync when storage is blocked", () => {
    vi.stubGlobal("localStorage", {
      getItem: () => {
        throw new Error("blocked");
      },
      setItem: () => {
        throw new Error("blocked");
      },
    });
    const { first, second } = mountTwo();
    fireEvent.click(second);
    expect(name(first)).toBe("Theme: light. Switch to dark");
    expect(name(second)).toBe(name(first));
  });
});
