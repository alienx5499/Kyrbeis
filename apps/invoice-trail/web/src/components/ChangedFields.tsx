import { fieldChanges } from "../lib/diff.js";
import { formatInr } from "../lib/inr.js";

const MONEY_FIELDS = new Set(["total"]);

function show(field: string, value: unknown): { text: string; mono: boolean } {
  if (value === undefined || value === null) return { text: "none", mono: false };
  if (MONEY_FIELDS.has(field) && typeof value === "string" && /^-?\d+$/.test(value)) {
    return { text: formatInr(value), mono: true };
  }
  if (typeof value === "string") return { text: value, mono: false };
  return { text: JSON.stringify(value), mono: true };
}

/** The fields that changed: old value struck in red, new value beside it (D11.3). */
export function ChangedFields(props: {
  previous: Record<string, unknown>;
  current: Record<string, unknown>;
}) {
  const changes = fieldChanges(props.previous, props.current);
  return (
    <ul data-testid="changed-fields" className="kk-inv-list kk-wrap">
      {changes.map((c) => {
        const before = show(c.field, c.before);
        const after = show(c.field, c.after);
        return (
          <li key={c.field} className="kk-wrap">
            <strong>{c.field}</strong>{" "}
            {c.hadBefore && (
              <>
                <span className={before.mono ? "kk-struck mono" : "kk-struck"}>
                  {before.text}
                </span>{" "}
              </>
            )}
            <span className={after.mono ? "mono" : undefined}>{after.text}</span>
          </li>
        );
      })}
    </ul>
  );
}
