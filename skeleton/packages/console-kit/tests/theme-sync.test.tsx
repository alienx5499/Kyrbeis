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

function pressed(switchEl: Element): string[] {
  return Array.from(switchEl.querySelectorAll("button[aria-pressed='true']")).map(
    (b) => b.textContent ?? "",
  );
}

function mountTwo() {
  const { container } = render(
    <div>
      <ThemeSwitch />
      <ThemeSwitch />
    </div>,
  );
  const [first, second] = Array.from(container.querySelectorAll(".kk-theme-switch"));
  if (!first || !second) throw new Error("expected two theme switches");
  return { first, second };
}

function button(switchEl: Element, name: string): HTMLButtonElement {
  const found = Array.from(switchEl.querySelectorAll("button")).find((b) => b.textContent === name);
  if (!found) throw new Error(`no ${name} chip`);
  return found;
}

describe("two_theme_switches_stay_in_sync (H15.11)", () => {
  it("mounts two fieldsets with the kk-theme-switch class", () => {
    const { first, second } = mountTwo();
    expect(first.tagName).toBe("FIELDSET");
    expect(second.tagName).toBe("FIELDSET");
  });

  it("choosing dark in the first switch presses dark in the second", () => {
    const { first, second } = mountTwo();
    fireEvent.click(button(first, "dark"));
    expect(pressed(first)).toEqual(["dark"]);
    expect(pressed(second)).toEqual(["dark"]);
    expect(document.documentElement.dataset.theme).toBe("dark");
  });

  it("works in both directions and for every choice", () => {
    const { first, second } = mountTwo();
    for (const [from, to] of [
      [first, "light"],
      [second, "dark"],
      [first, "system"],
    ] as const) {
      fireEvent.click(button(from, to));
      expect(pressed(first)).toEqual([to]);
      expect(pressed(second)).toEqual([to]);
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
    fireEvent.click(button(second, "light"));
    expect(pressed(first)).toEqual(["light"]);
    expect(pressed(second)).toEqual(["light"]);
  });
});
