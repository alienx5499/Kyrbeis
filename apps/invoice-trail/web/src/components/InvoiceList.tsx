import { ApiError, type ApiClient } from "@kyrbeis/console-kit";
import { formatInr } from "../lib/inr.js";
import { loadInvoiceRows, type InvoiceRow } from "../lib/translate.js";
import { EmptyView, ErrorView } from "./States.js";

const wrap = { minWidth: 0, overflowWrap: "anywhere" } as const;

function Row({ row }: { row: InvoiceRow }) {
  return (
    <li className="card" data-testid="invoice-row" style={wrap}>
      <strong>{row.number}</strong> <span className="muted">{row.date}</span>
      <p style={{ margin: 0, ...wrap }}>{row.buyer}</p>
      <p style={{ margin: 0, ...wrap }}>
        {formatInr(row.total)} <span className="status">{row.status}</span>
      </p>
    </li>
  );
}

/** Business view: the invoices of one financial year from one Index_Document request. */
export async function InvoiceList(props: { client: ApiClient; ledgerId: string; fy: number }) {
  let rows: InvoiceRow[];
  try {
    rows = await loadInvoiceRows(props.client, props.ledgerId, props.fy);
  } catch (e) {
    if (e instanceof ApiError) return <ErrorView error={e} />;
    throw e;
  }
  if (rows.length === 0) {
    return <EmptyView message={`No invoices recorded for FY ${props.fy}.`} />;
  }
  const total = rows.reduce((sum, r) => sum + BigInt(r.total), 0n);
  return (
    <div style={wrap}>
      <ul style={{ listStyle: "none", margin: 0, padding: 0, minWidth: 0 }}>
        {rows.map((r) => (
          <Row key={r.invoiceId} row={r} />
        ))}
      </ul>
      <p data-testid="invoice-total" style={wrap}>
        <strong>Total</strong> {formatInr(total.toString())}
      </p>
    </div>
  );
}
