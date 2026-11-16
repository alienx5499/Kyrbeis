import { appUrls } from "./appUrls.js";

// Without an app URL the link falls back to the apps section of this page.
const FALLBACK = "/#apps";
const { agentWitness, invoiceTrail } = appUrls();

export const NAV = [
  { label: "Home", href: "/" },
  { label: "Agent Witness", href: agentWitness ?? FALLBACK },
  { label: "Invoice Trail", href: invoiceTrail ?? FALLBACK },
  { label: "Be the DBA", href: agentWitness === null ? FALLBACK : `${agentWitness}/dba` },
];
