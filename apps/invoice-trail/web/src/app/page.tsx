// Composition root of the web app: builds the client from the environment.
import { FySwitch } from "../components/FySwitch.js";
import { Hero } from "../components/Hero.js";
import { InvoiceList } from "../components/InvoiceList.js";
import { createClient } from "../lib/client.js";
import { readConfig } from "../lib/config.js";
import { currentFy, parseFy, yearsWithInvoices } from "../lib/fy.js";

export const dynamic = "force-dynamic";

export default async function Page({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  const asked = parseFy((await searchParams).fy);
  const config = readConfig(process.env);
  const client = createClient(config.apiUrl, fetch);
  const today = new Date();
  const years = await yearsWithInvoices(client, config.ledgerId, today);
  const fy = asked ?? years[0] ?? currentFy(today);
  return (
    <>
      <Hero />
      <FySwitch years={years} shown={fy} />
      <h2>Invoices, FY {fy}</h2>
      <InvoiceList client={client} ledgerId={config.ledgerId} fy={fy} />
    </>
  );
}
