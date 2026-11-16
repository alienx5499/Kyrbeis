// Public URL of the other app; empty or unset means its links are left out.
const agentWitness = (process.env.NEXT_PUBLIC_AGENT_WITNESS_URL ?? "").replace(/\/$/, "");

export interface NavItem {
  label: string;
  href: string;
}

/** The proof area (id="verify") exists only on the invoice page, so Verify is listed only there. */
export function navFor(pathname: string | null | undefined): NavItem[] {
  const onInvoice = (pathname ?? "").startsWith("/invoices/");
  return [
    { label: "Invoices", href: "/" },
    ...(onInvoice ? [{ label: "Verify", href: "#verify" }] : []),
    // Both items point at the other app, so without its URL they are left out.
    ...(agentWitness === "" ? [] : [{ label: "Be the DBA", href: `${agentWitness}/dba` }]),
    ...(agentWitness === "" ? [] : [{ label: "Agent Witness", href: agentWitness }]),
  ];
}
