import type { ApiError } from "../api.js";
import type { ReportJson } from "../api-types.js";
import { LiveRegion } from "../lib/liveRegion.js";
import { Card } from "../shapes/Card.js";
import { HexValue, shortHash } from "../views/HexValue.js";
import { EmptyView, ErrorView, LoadingView } from "../views/StateViews.js";
import { describeFinding, describeIncomplete } from "./findings.js";

export interface TamperAlarmProps {
  report?: ReportJson;
  loading?: boolean;
  error?: ApiError;
}

/** "History matches" only when nothing at all argues against it (C6.5 to C6.7). */
export function isMatch(report: ReportJson): boolean {
  return (
    report.clean &&
    report.complete &&
    !report.truncated &&
    report.findings.length === 0 &&
    report.incomplete.length === 0
  );
}

function announcement(report: ReportJson): string {
  if (report.findings.length > 0) {
    return `Tamper alarm: ${report.findings.map(describeFinding).join(" ")}`;
  }
  if (isMatch(report)) return "History matches";
  return "Verification incomplete";
}

export function TamperAlarm({ report, loading, error }: TamperAlarmProps) {
  if (error !== undefined) return <ErrorView error={error} />;
  if (loading === true) return <LoadingView label="Verifying" />;
  if (report === undefined) return <EmptyView message="No verification result yet." />;

  const hasFindings = report.findings.length > 0;
  const match = isMatch(report);
  const notComplete = !report.complete || report.truncated || report.incomplete.length > 0;

  return (
    <Card tone={hasFindings ? "alarm" : "paper"}>
      {hasFindings && (
        <>
          <p className="status status-failed kk-alarm-title">
            <span aria-hidden="true">{"\u26A0"}</span> Tamper detected
          </p>
          <ul className="kk-findings">
            {report.findings.map((finding, index) => (
              <li key={index}>
                {describeFinding(finding)}
                {finding.kind === "revision_altered" && (
                  <span className="kk-leaves">
                    <s className="kk-mark-tampered" title={finding.expected_leaf}>
                      {shortHash(finding.expected_leaf)}
                    </s>{" "}
                    <HexValue name="actual_leaf" value={finding.actual_leaf} />{" "}
                    <span className="kk-hash-words">hash no longer fits</span>
                  </span>
                )}
              </li>
            ))}
          </ul>
        </>
      )}
      {notComplete && (
        <div className="status status-pending">
          <p>
            <span aria-hidden="true">{"\u29D7"}</span> Verification incomplete
            {report.truncated ? ": the report was cut short." : "."}
          </p>
          {report.incomplete.map((item, index) => (
            <p key={index}>{describeIncomplete(item)}</p>
          ))}
        </div>
      )}
      {match && (
        <p className="status status-ok">
          <span aria-hidden="true">{"\u2713"}</span> History matches
        </p>
      )}
      <LiveRegion message={announcement(report)} />
    </Card>
  );
}
