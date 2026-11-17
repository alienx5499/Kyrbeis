import { type ApiClient, ApiError, Card, EmptyView, ErrorView } from "@kyrbeis/console-kit";
import { withBase } from "../lib/basePath.js";
import { formatInr } from "../lib/inr.js";
import { type InvoiceRow, loadInvoiceRows } from "../lib/translate.js";

function Status({ status }: { status: string }) {
  if (status === "cancelled") return <span className="kk-struck">cancelled</span>;
  if (status === "edited") return <span className="kk-note">edited</span>;
  return <span>{status}</span>;
}

function InvoiceNumber({ row }: { row: InvoiceRow }) {
  if (row.kind === "credit_note") {
    return <a href={withBase(`/invoices/${row.invoiceId}`)}>{row.number}</a>;
  }
  return <strong>{row.number}</strong>;
}

function Row({ row }: { row: InvoiceRow }) {
  return (
    <li data-testid="invoice-row" className="kk-inv-row kk-wrap">
      <Card>
        <InvoiceNumber row={row} /> <span className="mono">{row.date}</span>
        <p className="kk-wrap">{row.buyer}</p>
        <p className="kk-wrap">
          <span className="mono">{formatInr(row.total)}</span> <Status status={row.status} />
        </p>
      </Card>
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
    <div className="kk-wrap">
      <ul className="kk-inv-list">
        {rows.map((r) => (
          <Row key={r.invoiceId} row={r} />
        ))}
      </ul>
      <p data-testid="invoice-total" className="kk-inv-total">
        <strong>Total</strong> <span className="mono">{formatInr(total.toString())}</span>
      </p>
    </div>
  );
}
