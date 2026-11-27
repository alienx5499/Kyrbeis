import { ApiError } from "../api.js";

/** What an app route answers on failure: a status and `{ error: code, message }`. */
export interface ErrorReply {
  status: number;
  body: { error: string; message: string };
}

/** An API error keeps its code and message (unknown_* is 404, else 502); anything else is a fixed 500. */
export function routeError(e: unknown): ErrorReply {
  if (e instanceof ApiError) {
    return {
      status: e.code.startsWith("unknown_") ? 404 : 502,
      body: { error: e.code, message: e.message },
    };
  }
  return {
    status: 500,
    body: {
      error: "internal",
      message: "Something went wrong on the server. Reload to try again.",
    },
  };
}

export function badRequest(message: string): ErrorReply {
  return { status: 400, body: { error: "bad_request", message } };
}

/** Sends a route reply as JSON with its status. */
export function toResponse({ status, body }: { status: number; body: unknown }): Response {
  return Response.json(body, { status });
}
