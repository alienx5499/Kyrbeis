import type { ReportJson } from "@kyrbeis/console-kit";
import type { SandboxView } from "./load.js";

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

function isRow(v: unknown): boolean {
  return (
    isRecord(v) &&
    typeof v.table === "string" &&
    typeof v.documentId === "string" &&
    typeof v.version === "number" &&
    typeof v.seq === "number" &&
    typeof v.party === "string" &&
    typeof v.amount === "string"
  );
}

function isReport(v: unknown): v is ReportJson {
  return (
    isRecord(v) &&
    Array.isArray(v.findings) &&
    Array.isArray(v.incomplete) &&
    typeof v.truncated === "boolean" &&
    typeof v.clean === "boolean" &&
    typeof v.complete === "boolean"
  );
}

/** True when a reply has the shape of a SandboxView: rows, a report and the proofs list. */
export function isSandboxView(v: unknown): v is SandboxView {
  return (
    isRecord(v) &&
    Array.isArray(v.rows) &&
    v.rows.every(isRow) &&
    isReport(v.report) &&
    Array.isArray(v.proofs)
  );
}
