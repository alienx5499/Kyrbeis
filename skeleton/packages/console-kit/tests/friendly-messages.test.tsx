import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { FIXED_ERROR, MALFORMED, PageError, routeError } from "../src/index.js";

afterEach(cleanup);

/** Every message must tell the reader what to do next. */
const NEXT_STEP = /(try again|reload)/i;

const NETWORK = "The night crew can't reach the ledger right now. Try again in a minute.";
const MALFORMED_TEXT = "The ledger sent something this page can't read. Reload to try again.";
const INTERNAL = "Something went wrong on the server. Reload to try again.";
const PAGE = "This page didn't load. Use the Try again button.";

describe("friendly messages", () => {
  it("uses the new network message and names a next step", () => {
    expect(FIXED_ERROR.message).toBe(NETWORK);
    expect(FIXED_ERROR.message).toMatch(NEXT_STEP);
    expect(FIXED_ERROR.code).toBe("network");
  });

  it("uses the new malformed-reply message and names a next step", () => {
    expect(MALFORMED.message).toBe(MALFORMED_TEXT);
    expect(MALFORMED.message).toMatch(NEXT_STEP);
    expect(MALFORMED.code).toBe("malformed");
  });

  it("uses the new internal route message and names a next step", () => {
    const reply = routeError(new Error("boom"));
    expect(reply.body).toEqual({ error: "internal", message: INTERNAL });
    expect(reply.body.message).toMatch(NEXT_STEP);
  });

  it("uses the new page failure message and names a next step", () => {
    render(<PageError retry={() => {}} />);
    const text = screen.getByRole("alert").textContent ?? "";
    expect(text).toContain(PAGE);
    expect(text).toMatch(NEXT_STEP);
  });

  it("uses no em dash in any message", () => {
    for (const m of [NETWORK, MALFORMED_TEXT, INTERNAL, PAGE]) expect(m).not.toContain("\u2014");
  });
});
