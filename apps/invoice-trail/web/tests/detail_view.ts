// Loads the CA view through the loader, then builds the props-only component.
import type { ApiClient } from "@kyrbeis/console-kit";
import { InvoiceDetail } from "../src/components/InvoiceDetail.js";
import { loadInvoiceDetail } from "../src/lib/invoiceDetail.js";
import { DOC, L } from "./helpers.js";

export async function detailView(client: ApiClient, ledgerId = L, id = DOC) {
  return InvoiceDetail({ detail: await loadInvoiceDetail(client, ledgerId, id) });
}
