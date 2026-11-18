import { ZONE_PATHS } from "@kyrbeis/console-kit";

// Same-site paths: the Site rewrites /witness and /invoices to the two Zones (H13.2).
export const NAV = [
  { label: "Home", href: "/" },
  { label: "Agent Witness", href: ZONE_PATHS.witness },
  { label: "Invoice Trail", href: ZONE_PATHS.invoices },
  { label: "Be the DBA", href: ZONE_PATHS.dba },
];
