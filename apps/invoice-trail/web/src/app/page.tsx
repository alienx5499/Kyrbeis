// Composition root of the web app: builds the client from the environment.

import { createApiClient } from "@kyrbeis/console-kit";
import { FySwitch } from "../components/FySwitch.js";
import { Hero } from "../components/Hero.js";
import { InvoiceList } from "../components/InvoiceList.js";
import { readConfig } from "../lib/config.js";
import { parseFy } from "../lib/fy.js";
import { loadInvoiceHome } from "../lib/invoiceList.js";

export const dynamic = "force-dynamic";

export default async function Page({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  const asked = parseFy((await searchParams).fy);
  const config = readConfig(process.env);
  const client = createApiClient(config.apiUrl, fetch);
  const { years, fy, list } = await loadInvoiceHome(client, config.ledgerId, new Date(), asked);
  return (
    <>
      <Hero />
      <FySwitch years={years} shown={fy} />
      <h2>Invoices, FY {fy}</h2>
      <InvoiceList list={list} fy={fy} />
    </>
  );
}
