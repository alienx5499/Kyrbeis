"use client";
import { useState } from "react";
import { LiveRegion } from "../lib/liveRegion.js";
import { Button } from "../shapes/Button.js";

/** The first 4 and last 4 digits with an ellipsis; short values stay whole. */
export function shortHash(value: string): string {
  return value.length <= 8 ? value : `${value.slice(0, 4)}…${value.slice(-4)}`;
}

/**
 * A hash as its Short_Hash, with the full hash in `title` and in text for assistive
 * technology, and a copy button that copies the full hash.
 */
export function HexValue({
  name,
  value,
  struck = false,
}: {
  name: string;
  value: string;
  /** The value that no longer matches: struck through, with a word for screen readers. */
  struck?: boolean;
}) {
  const [message, setMessage] = useState("");

  async function copy() {
    try {
      await navigator.clipboard.writeText(value);
      setMessage("Copied");
    } catch {
      setMessage("Copy failed");
    }
  }

  return (
    <span className="row">
      <code className={struck ? "hex kk-hex kk-mark-tampered" : "hex kk-hex"} title={value}>
        <span aria-hidden="true">{shortHash(value)}</span>
        <span className="sr-only">{value}</span>
      </code>
      {struck ? (
        <span className="sr-only">(expected value, struck out: no longer matches)</span>
      ) : null}
      <Button variant="secondary" onClick={copy}>
        Copy {name}
      </Button>
      <LiveRegion message={message} />
    </span>
  );
}
