import { TamperAlarm } from "@kyrbeis/console-kit";
import type { HeadCheck } from "../lib/head.js";

/** Result of the online head check: a confirmation line or the Kit's tamper alarm. */
export function HeadCheckNote({ check }: { check: HeadCheck }) {
  if (check.state === "hidden") return <TamperAlarm report={check.report} />;
  if (check.state === "confirmed") {
    return (
      <p className="status status-ok">
        <span aria-hidden="true">{"\u2713"}</span> Version check: confirmed newest with the ledger
      </p>
    );
  }
  return null;
}
