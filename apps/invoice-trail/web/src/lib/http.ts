import { ApiError } from "@kyrbeis/console-kit";

/** JSON { error, message } for an upstream or input error; never echoes anything else. */
export function errorResponse(e: unknown): Response {
  if (e instanceof ApiError) {
    const status = e.code.startsWith("unknown_") ? 404 : 502;
    return Response.json({ error: e.code, message: e.message }, { status });
  }
  return Response.json({ error: "internal", message: "Something went wrong." }, { status: 500 });
}

export function badRequest(message: string): Response {
  return Response.json({ error: "bad_request", message }, { status: 400 });
}
