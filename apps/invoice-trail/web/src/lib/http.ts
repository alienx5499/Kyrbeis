import { badRequest as badRequestReply, type ErrorReply, routeError } from "@kyrbeis/console-kit";

const toResponse = ({ status, body }: ErrorReply) => Response.json(body, { status });

/** JSON { error, message } for an upstream or input error; never echoes anything else. */
export function errorResponse(e: unknown): Response {
  return toResponse(routeError(e));
}

export function badRequest(message: string): Response {
  return toResponse(badRequestReply(message));
}
