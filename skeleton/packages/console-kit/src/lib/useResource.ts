import { useEffect, useState } from "react";
import { ApiError, FIXED_ERROR } from "../api.js";

export type ResourceState<T> =
  | { status: "loading" }
  | { status: "ready"; data: T }
  | { status: "error"; error: ApiError };

function toApiError(e: unknown): ApiError {
  return e instanceof ApiError ? e : FIXED_ERROR;
}

/** Runs `load` whenever `deps` change; results of superseded or unmounted runs are ignored. */
export function useResource<T>(load: () => Promise<T>, deps: readonly unknown[]): ResourceState<T> {
  const [state, setState] = useState<ResourceState<T>>({ status: "loading" });

  useEffect(() => {
    let live = true;
    setState({ status: "loading" });
    let pending: Promise<T>;
    try {
      pending = load();
    } catch (e) {
      pending = Promise.reject(e);
    }
    pending.then(
      (data) => {
        if (live) setState({ status: "ready", data });
      },
      (e: unknown) => {
        if (live) setState({ status: "error", error: toApiError(e) });
      },
    );
    return () => {
      live = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);

  return state;
}
