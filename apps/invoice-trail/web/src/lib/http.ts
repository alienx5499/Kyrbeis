import { badRequest as badRequestReply, routeError, toResponse } from "@kyrbeis/console-kit";

/** JSON { error, message } for an upstream or input error; never echoes anything else. */
export function errorResponse(e: unknown): Response {
  return toResponse(routeError(e));
}

export function badRequest(message: string): Response {
  return toResponse(badRequestReply(message));
}
