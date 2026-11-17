import type { ReactNode } from "react";

export type MarkKind = "sealed" | "waiting" | "tampered" | "verified";

const WORD: Record<MarkKind, string> = {
  sealed: "sealed to Bitcoin",
  waiting: "waiting for a seal",
  tampered: "tampered",
  verified: "verified",
};

/** The hand-drawn tick: two short strokes, slightly off true. */
function Tick() {
  return (
    <svg className="kk-tick" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
      <path d="M3.5 12.8 L9.2 19 L20.5 5.2" />
    </svg>
  );
}

/**
 * One pen mark with a word for screen readers, so colour is never the only signal (D3.5).
 * When the visible text already holds the word, no second word is added (H15.4).
 */
export function Mark({ kind, children }: { kind: MarkKind; children?: ReactNode }) {
  const saysWord =
    typeof children === "string" && children.toLowerCase().includes(WORD[kind].toLowerCase());
  return (
    <span className={`kk-mark-${kind}`}>
      {kind === "verified" ? <Tick /> : null}
      {children}
      {saysWord ? null : <span className="sr-only"> ({WORD[kind]})</span>}
    </span>
  );
}
