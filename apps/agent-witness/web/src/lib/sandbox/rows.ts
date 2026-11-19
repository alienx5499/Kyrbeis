import { type ApiClient, ApiError, type FindingJson } from "@kyrbeis/console-kit";
import { limiter } from "../limit.js";

/** Table of the demo data. See skeleton/crates/kyrbeis-sandbox/src/domain/demo.rs (TABLE). */
export const DEMO_TABLE = "payments";

/**
 * The twelve document ids of the demo data, in journal order. They match `PAYMENTS` and `CREDIT`
 * in skeleton/crates/kyrbeis-sandbox/src/domain/demo.rs.
 */
export const DEMO_ROW_IDS = [
  "00000000-0000-4000-8000-0000000000a1",
  "00000000-0000-4000-8000-0000000000a2",
  "00000000-0000-4000-8000-0000000000a3",
  "00000000-0000-4000-8000-0000000000a4",
  "00000000-0000-4000-8000-0000000000a5",
  "00000000-0000-4000-8000-0000000000a6",
  "00000000-0000-4000-8000-0000000000a7",
  "00000000-0000-4000-8000-0000000000a8",
  "00000000-0000-4000-8000-0000000000a9",
  "00000000-0000-4000-8000-0000000000aa",
  "00000000-0000-4000-8000-0000000000ab",
  "00000000-0000-4000-8000-0000000000ac",
] as const;

export interface SandboxRow {
  table: string;
  documentId: string;
  version: number;
  seq: number;
  party: string;
  /** Pence, as stored. */
  amount: string;
  transaction: string;
  date: string;
}

export interface RowRef {
  table: string;
  document_id: string;
  version: number;
}

/** The row a finding names: only revision_altered names one. */
export function findingRef(f: FindingJson): RowRef | null {
  return f.kind === "revision_altered"
    ? { table: f.table, document_id: f.document_id, version: f.version }
    : null;
}

export function rowIs(row: SandboxRow, ref: RowRef | null): boolean {
  return (
    ref !== null &&
    row.table === ref.table &&
    row.documentId === ref.document_id &&
    row.version === ref.version
  );
}

/** Findings that no listed row can host. They are shown at the top of the result, never dropped. */
export function unhostedFindings(rows: SandboxRow[], findings: FindingJson[]): FindingJson[] {
  return findings.filter((f) => !rows.some((row) => rowIs(row, findingRef(f))));
}

const text = (v: unknown): string => (typeof v === "string" ? v : "");

async function readRow(
  client: ApiClient,
  ledgerId: string,
  id: string,
): Promise<SandboxRow | null> {
  try {
    const r = await client.document(ledgerId, DEMO_TABLE, id);
    const data = (r.canonical?.data ?? {}) as Record<string, unknown>;
    return {
      table: r.table,
      documentId: r.document_id,
      version: r.version,
      seq: r.seq,
      party: text(data.party),
      amount: text(data.amount),
      transaction: text(data.transaction),
      date: text(data.date),
    };
  } catch (e) {
    if (e instanceof ApiError && e.code === "unknown_document") return null;
    throw e;
  }
}

/** Reads the current revision of each demo row, at most MAX_CONCURRENT at once; an unknown document drops that row. */
export async function readRows(client: ApiClient, ledgerId: string): Promise<SandboxRow[]> {
  const run = limiter();
  const rows = await Promise.all(
    DEMO_ROW_IDS.map((id) => run(() => readRow(client, ledgerId, id))),
  );
  return rows.filter((r): r is SandboxRow => r !== null);
}
