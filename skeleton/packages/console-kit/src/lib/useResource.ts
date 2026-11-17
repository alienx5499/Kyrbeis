"use client";
import { useEffect, useRef, useState } from "react";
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
  // `load` is a fresh closure on every render; the caller's `deps` decide when to reload.
  const loadRef = useRef(load);
  loadRef.current = load;

  useEffect(() => {
    let live = true;
    setState({ status: "loading" });
    let pending: Promise<T>;
    try {
      pending = loadRef.current();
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
  }, [...deps]);

  return state;
}
