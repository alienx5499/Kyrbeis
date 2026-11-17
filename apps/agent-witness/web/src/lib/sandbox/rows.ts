import { type ApiClient, ApiError, type FindingJson } from "@kyrbeis/console-kit";

/** Table of the demo data. See skeleton/crates/kyrbeis-sandbox/src/domain/demo.rs (TABLE). */
export const DEMO_TABLE = "payments";

/**
 * The three document ids of the demo data, in journal order. They match `ROWS` in
 * skeleton/crates/kyrbeis-sandbox/src/domain/demo.rs; the fourth entry there re-puts the first.
 */
export const DEMO_ROW_IDS = [
  "00000000-0000-4000-8000-0000000000a1",
  "00000000-0000-4000-8000-0000000000a2",
  "00000000-0000-4000-8000-0000000000a3",
] as const;

export interface SandboxRow {
  table: string;
  documentId: string;
  version: number;
  seq: number;
  party: string;
  /** Paisa, as stored. */
  amount: string;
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

/** Reads the current revision of each demo row; an unknown document drops that row. */
export async function readRows(client: ApiClient, ledgerId: string): Promise<SandboxRow[]> {
  const out: SandboxRow[] = [];
  for (const id of DEMO_ROW_IDS) {
    try {
      const r = await client.document(ledgerId, DEMO_TABLE, id);
      const data = (r.canonical?.["data"] ?? {}) as Record<string, unknown>;
      out.push({
        table: r.table,
        documentId: r.document_id,
        version: r.version,
        seq: r.seq,
        party: text(data["party"]),
        amount: text(data["amount"]),
      });
    } catch (e) {
      if (e instanceof ApiError && e.code === "unknown_document") continue;
      throw e;
    }
  }
  return out;
}
