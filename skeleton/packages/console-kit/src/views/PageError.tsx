"use client";
import { ApiError } from "../api.js";
import { Button } from "../shapes/Button.js";
import { ErrorView } from "./StateViews.js";

const PAGE_FAILED = new ApiError("error", "This page didn't load. Use the Try again button.");

/** A route error screen: a fixed message (the thrown text is never shown) and a retry button. */
export function PageError({ retry }: { retry: () => void }) {
  return (
    <div className="kk-wrap">
      <ErrorView error={PAGE_FAILED} />
      <Button variant="secondary" onClick={retry}>
        Try again
      </Button>
    </div>
  );
}
