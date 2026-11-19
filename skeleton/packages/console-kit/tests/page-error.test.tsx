import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PageError } from "../src/index.js";

afterEach(cleanup);

describe("PageError", () => {
  it("shows a fixed alert and calls retry", () => {
    const retry = vi.fn();
    render(<PageError retry={retry} />);
    expect(screen.getByRole("alert").textContent).toContain("could not be shown");
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(retry).toHaveBeenCalledOnce();
  });
});
