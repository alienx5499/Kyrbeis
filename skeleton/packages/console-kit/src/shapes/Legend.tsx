import { Mark, type MarkKind } from "./Mark.js";

const LABEL: Record<MarkKind, string> = {
  sealed: "sealed to Bitcoin",
  waiting: "waiting for a seal",
  tampered: "no longer matches",
  verified: "checked",
};

/** A one-line key to the marks a page uses; render it once per page (D3.6). */
export function Legend({ marks }: { marks: MarkKind[] }) {
  return (
    <ul className="kk-legend" aria-label="Legend">
      {marks.map((kind) => (
        <li key={kind}>
          <Mark kind={kind}>{LABEL[kind]}</Mark>
        </li>
      ))}
    </ul>
  );
}
