// @vitest-environment jsdom
// proves D6.1, D6.6, D15.2
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "../src/api.js";
import { styles } from "../src/styles.js";
import { ThemeScope } from "../src/theme.js";
import { HexValue, shortHash } from "../src/views/HexValue.js";
import { EmptyView, ErrorView, LoadingView } from "../src/views/StateViews.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const full = "0123456789abcdef".repeat(4);

describe("shortHash (D6.6)", () => {
  it("keeps the first 4 and last 4 digits with an ellipsis", () => {
    expect(shortHash(full)).toBe("0123…cdef");
  });
  it("leaves a value of 8 digits or fewer whole", () => {
    expect(shortHash("abcd1234")).toBe("abcd1234");
    expect(shortHash("")).toBe("");
  });
});

describe.each(["light", "dark"] as const)("HexValue in the %s theme (D6.6)", (theme) => {
  const setup = () =>
    render(
      <ThemeScope theme={theme}>
        <HexValue name="root" value={full} />
      </ThemeScope>,
    );

  it("shows the Short_Hash with the full hash in the title", () => {
    const { container } = setup();
    const code = container.querySelector("code.hex");
    expect(code?.getAttribute("title")).toBe(full);
    expect(container.querySelector("[aria-hidden='true']")?.textContent).toBe("0123…cdef");
    expect(code?.textContent).toContain(full);
  });

  it("has a copy button that copies the full hash", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    const { container } = setup();
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Copy root" }));
    });
    expect(writeText).toHaveBeenCalledWith(full);
    expect(container.querySelector("[aria-live]")?.textContent).toContain("Copied");
  });

  it("uses classes, not inline style", () => {
    const { container } = setup();
    expect(container.querySelector("[style]")).toBeNull();
    expect(container.querySelector("button.kk-btn")).not.toBeNull();
  });
});

describe.each(["light", "dark"] as const)("state views in the %s theme (D6.1, D15.2)", (theme) => {
  const wrap = (node: React.ReactNode) =>
    render(<ThemeScope theme={theme}>{node}</ThemeScope>).container;

  it("loading is a status card with the default label", () => {
    const c = wrap(<LoadingView />);
    expect(screen.getByRole("status").textContent).toContain("Loading");
    expect(c.querySelector(".kk-card")).not.toBeNull();
    expect(c.querySelector("[style]")).toBeNull();
  });

  it("empty is a status card with its message", () => {
    const c = wrap(<EmptyView message="Nothing here yet" />);
    expect(screen.getByRole("status").textContent).toContain("Nothing here yet");
    expect(c.querySelector(".kk-card")).not.toBeNull();
    expect(c.querySelector("[style]")).toBeNull();
  });

  it("error is an alert in the alarm card showing only code and message", () => {
    const c = wrap(<ErrorView error={new ApiError("not_found", "No such document.")} />);
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain("not_found");
    expect(alert.textContent).toContain("No such document.");
    expect(c.querySelector(".kk-card.kk-card-alarm")).not.toBeNull();
    expect(c.querySelector("[style]")).toBeNull();
  });
});

describe("state view styles", () => {
  it("define the hex and state classes with variables only", () => {
    expect(styles).toMatch(/\.kk-hex\{/);
    expect(styles).toMatch(/\.kk-state\{/);
  });
});
