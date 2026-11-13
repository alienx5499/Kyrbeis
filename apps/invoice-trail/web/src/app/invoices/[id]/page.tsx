// Composition root of the CA view: builds the client from the environment.
import { notFound } from "next/navigation";
import { InvoiceDetail } from "../../../components/InvoiceDetail.js";
import { createClient } from "../../../lib/client.js";
import { readConfig } from "../../../lib/config.js";

export const dynamic = "force-dynamic";

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

export default async function Page({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  if (!UUID.test(id)) notFound();
  const config = readConfig(process.env);
  const client = createClient(config.apiUrl, fetch);
  return <InvoiceDetail client={client} ledgerId={config.ledgerId} id={id} />;
}
