import { withBase } from "../lib/basePath.js";

/** One `?fy=YYYY` link per financial year that has invoices; the shown year is marked. */
export function FySwitch(props: { years: number[]; shown: number }) {
  if (props.years.length === 0) return null;
  return (
    <nav aria-label="Financial year">
      <ul className="kk-inv-list">
        {props.years.map((fy) => (
          <li key={fy}>
            <a
              href={`${withBase("/")}?fy=${fy}`}
              aria-current={fy === props.shown ? "page" : undefined}
            >
              FY {fy}
            </a>
          </li>
        ))}
      </ul>
    </nav>
  );
}
