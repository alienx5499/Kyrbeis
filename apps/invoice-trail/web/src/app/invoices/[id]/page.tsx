// Composition root of the CA view: builds the client from the environment.

import { createApiClient } from "@kyrbeis/console-kit";
import { notFound } from "next/navigation";
import { InvoiceDetail } from "../../../components/InvoiceDetail.js";
import { readConfig } from "../../../lib/config.js";
import { loadInvoiceDetail } from "../../../lib/invoiceDetail.js";

export const dynamic = "force-dynamic";

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

export default async function Page({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  if (!UUID.test(id)) notFound();
  const config = readConfig(process.env);
  const client = createApiClient(config.apiUrl, fetch);
  const detail = await loadInvoiceDetail(client, config.ledgerId, id);
  return <InvoiceDetail detail={detail} />;
}
