import { describe, expect, it } from "vitest";
import { ApiError, badRequest, routeError, toResponse } from "../src/index.js";

describe("route error replies share one shape: { error: code, message }", () => {
  it("maps unknown_* to 404 and keeps code and message", () => {
    expect(routeError(new ApiError("unknown_document", "No such document."))).toEqual({
      status: 404,
      body: { error: "unknown_document", message: "No such document." },
    });
  });

  it("maps other API errors to 502", () => {
    expect(routeError(new ApiError("malformed", "m"))).toEqual({
      status: 502,
      body: { error: "malformed", message: "m" },
    });
  });

  it("never echoes a non-API error", () => {
    expect(routeError(new Error("secret detail"))).toEqual({
      status: 500,
      body: {
        error: "internal",
        message: "Something went wrong on the server. Reload to try again.",
      },
    });
  });

  it("builds a 400 bad_request", () => {
    expect(badRequest("Bad query.")).toEqual({
      status: 400,
      body: { error: "bad_request", message: "Bad query." },
    });
  });

  it("sends a reply as JSON with its status", async () => {
    const res = toResponse(badRequest("Bad query."));
    expect(res.status).toBe(400);
    expect(res.headers.get("content-type")).toBe("application/json");
    expect(await res.text()).toBe('{"error":"bad_request","message":"Bad query."}');
  });
});
