// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "../src/api.js";
import { LiveRegion } from "../src/lib/liveRegion.js";
import { EmptyView, ErrorView, LoadingView } from "../src/views/StateViews.js";
import { HexValue } from "../src/views/HexValue.js";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

describe("LiveRegion", () => {
  it("is an aria-live region that holds the message", () => {
    const { container } = render(<LiveRegion message="Verified in your browser" />);
    const region = container.querySelector("[aria-live]");
    expect(region).not.toBeNull();
    expect(region?.getAttribute("aria-live")).toBe("polite");
    expect(region?.textContent).toBe("Verified in your browser");
  });

  it("updates the same region when the message changes", () => {
    const { container, rerender } = render(<LiveRegion message="Checking" />);
    const region = container.querySelector("[aria-live]");
    rerender(<LiveRegion message="Failed" />);
    expect(container.querySelector("[aria-live]")).toBe(region);
    expect(region?.textContent).toBe("Failed");
  });
});

describe("state views", () => {
  it("EmptyView has role status and shows its message", () => {
    render(<EmptyView message="No revisions yet" />);
    expect(screen.getByRole("status").textContent).toContain("No revisions yet");
  });

  it("LoadingView has role status", () => {
    render(<LoadingView />);
    expect(screen.getByRole("status")).toBeTruthy();
  });

  it("ErrorView shows the code and message", () => {
    render(<ErrorView error={new ApiError("not_found", "No such document.")} />);
    const text = document.body.textContent ?? "";
    expect(text).toContain("not_found");
    expect(text).toContain("No such document.");
  });

  it("ErrorView shows nothing beyond code and message", () => {
    const err = Object.assign(new ApiError("bad", "Bad thing."), {
      stack: "STACK-TRACE-LEAK",
      detail: "SQL-LEAK",
    });
    render(<ErrorView error={err} />);
    const text = document.body.textContent ?? "";
    expect(text).not.toContain("STACK-TRACE-LEAK");
    expect(text).not.toContain("SQL-LEAK");
  });

  it("ErrorView renders markup in a message as text", () => {
    const { container } = render(<ErrorView error={new ApiError("x", "<img src=x onerror=1>")} />);
    expect(container.querySelector("img")).toBeNull();
    expect(container.textContent).toContain("<img src=x onerror=1>");
  });
});

describe("HexValue", () => {
  const value = "ab".repeat(32);

  it("renders the value in <code class=hex> with the full value in title", () => {
    const { container } = render(<HexValue name="root" value={value} />);
    const code = container.querySelector("code.hex");
    expect(code?.getAttribute("title")).toBe(value);
  });

  it("has a button named 'Copy {name}'", () => {
    render(<HexValue name="root" value={value} />);
    expect(screen.getByRole("button", { name: "Copy root" })).toBeTruthy();
  });

  it("copies the value and announces Copied", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    const { container } = render(<HexValue name="leaf" value={value} />);
    expect(container.querySelector("[aria-live]")?.textContent ?? "").not.toContain("Copied");
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "Copy leaf" }));
    });
    expect(writeText).toHaveBeenCalledWith(value);
    expect(container.querySelector("[aria-live]")?.textContent).toContain("Copied");
  });
});
