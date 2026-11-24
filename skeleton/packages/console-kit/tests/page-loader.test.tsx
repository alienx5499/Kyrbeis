// @vitest-environment jsdom
// The page counts as ready once React has hydrated it, not when every image has downloaded.
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { PageLoader } from "../src/loader/Loader.js";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

it("leaves without waiting for images to finish loading", () => {
  vi.useFakeTimers();
  vi.spyOn(document, "readyState", "get").mockReturnValue("interactive");
  const view = render(<PageLoader />);
  // on screen from the first paint, then seal, hold and fade: one timer per phase
  expect(view.container.querySelector("[data-loader]")).not.toBeNull();
  for (let i = 0; i < 4; i++) {
    act(() => {
      vi.advanceTimersByTime(6000);
    });
  }
  expect(view.container.querySelector("[data-loader]")).toBeNull();
});
