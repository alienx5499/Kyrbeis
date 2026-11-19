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

function mountTwo() {
  const { getAllByRole } = render(
    <div>
      <ThemeSwitch />
      <ThemeSwitch />
    </div>,
  );
  const [first, second] = getAllByRole("button");
  if (!first || !second) throw new Error("expected two theme buttons");
  return { first, second };
}

const label = (el: HTMLElement) => el.getAttribute("aria-label");

describe("two_theme_switches_stay_in_sync (H15.11)", () => {
  it("a click on either button moves both", () => {
    const { first, second } = mountTwo();
    fireEvent.click(first);
    expect(label(first)).toBe("Switch to day theme");
    expect(label(second)).toBe(label(first));
    fireEvent.click(second);
    expect(label(first)).toBe("Switch to night theme");
    expect(document.documentElement.dataset.theme).toBe("light");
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
    expect(label(first)).toBe("Switch to day theme");
    expect(label(second)).toBe(label(first));
  });
});
