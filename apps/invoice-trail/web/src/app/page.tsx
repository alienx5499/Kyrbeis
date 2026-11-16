// Composition root of the web app: builds the client from the environment.
import { Hero } from "../components/Hero.js";
import { InvoiceList } from "../components/InvoiceList.js";
import { createClient } from "../lib/client.js";
import { readConfig } from "../lib/config.js";

export const dynamic = "force-dynamic";

/** Indian financial year starts in April; the year it starts in names it. */
function defaultFy(today: Date): number {
  return today.getUTCMonth() >= 3 ? today.getUTCFullYear() : today.getUTCFullYear() - 1;
}

function parseFy(raw: string | string[] | undefined): number {
  return typeof raw === "string" && /^\d{4}$/.test(raw) ? Number(raw) : defaultFy(new Date());
}

export default async function Page({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  const fy = parseFy((await searchParams)["fy"]);
  const config = readConfig(process.env);
  const client = createClient(config.apiUrl, fetch);
  return (
    <>
      <Hero />
      <h2>Invoices, FY {fy}</h2>
      <InvoiceList client={client} ledgerId={config.ledgerId} fy={fy} />
    </>
  );
}
