import { ProofPath, TamperAlarm } from "@kyrbeis/console-kit";
import { formatGbp } from "../../lib/sandbox/gbp.js";
import type { SandboxView } from "../../lib/sandbox/load.js";
import { findingRef, rowIs } from "../../lib/sandbox/rows.js";

/**
 * The sandbox rows (D14.4). A row a finding names (table, document_id, version) gets a TamperAlarm
 * for that finding, and one ProofPath per revision_altered finding on it (D14.3). The visitor
 * chooses nothing: no row has a control.
 */
export function SandboxRows({ view }: { view: SandboxView }) {
  const { rows, report, proofs } = view;
  return (
    <ul className="kk-dba-rows" data-rows>
      {rows.map((row) => {
        const hits = report.findings.filter((f) => rowIs(row, findingRef(f)));
        const own = proofs.filter((p) => rowIs(row, p.ref));
        return (
          <li
            key={`${row.table}/${row.documentId}/${row.version}`}
            data-row={row.documentId}
            className="kk-dba-row"
          >
            <p className="kk-dba-values">
              <strong>{row.party}</strong> <span className="mono">{formatGbp(row.amount)}</span>{" "}
              <span className="kk-note">
                Transaction {row.transaction}, paid {row.date}
              </span>
            </p>
            {hits.map((f) => (
              <TamperAlarm
                key={JSON.stringify(f)}
                report={{
                  findings: [f],
                  incomplete: [],
                  truncated: false,
                  clean: false,
                  complete: true,
                }}
              />
            ))}
            {own.map((p) => (
              <ProofPath
                key={p.seq}
                revision={{ seq: p.seq, leaf_hash: p.actualLeaf }}
                proof={p.proof ?? undefined}
                digest={p.digest ?? undefined}
              />
            ))}
          </li>
        );
      })}
    </ul>
  );
}
