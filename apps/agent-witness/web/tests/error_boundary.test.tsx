// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import ErrorPage from "../src/app/error.js";

afterEach(cleanup);

describe("app_error_boundary", () => {
  it("shows the kit error view, never the thrown text, and retries on request", () => {
    const retry = vi.fn();
    render(<ErrorPage error={new Error("secret stack detail")} retry={retry} />);
    const alert = screen.getByRole("alert");
    expect(alert.textContent).not.toContain("secret");
    fireEvent.click(screen.getByRole("button", { name: /try again/i }));
    expect(retry).toHaveBeenCalledOnce();
  });
});
