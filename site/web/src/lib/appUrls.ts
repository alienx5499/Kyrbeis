// Public URLs of the two apps. Empty or unset gives null (D13.5, D13.6).
function read(value: string | undefined): string | null {
  const v = (value ?? "").trim().replace(/\/+$/, "");
  return v === "" ? null : v;
}

export interface AppUrls {
  agentWitness: string | null;
  invoiceTrail: string | null;
}

/** Read at call time; Next inlines the two literal names in the browser bundle. */
export function appUrls(): AppUrls {
  return {
    agentWitness: read(process.env.NEXT_PUBLIC_AGENT_WITNESS_URL),
    invoiceTrail: read(process.env.NEXT_PUBLIC_INVOICE_TRAIL_URL),
  };
}
