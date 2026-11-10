import { useState } from "react";
import { LiveRegion } from "../lib/liveRegion.js";

/** A hex value as text in a wrapping monospace element, with a copy button. */
export function HexValue({ name, value }: { name: string; value: string }) {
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
      <code className="hex">{value}</code>
      <button type="button" onClick={copy}>
        Copy {name}
      </button>
      <LiveRegion message={message} />
    </span>
  );
}
