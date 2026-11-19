/** The same-site paths the three apps use to link to each other (T12.1). */
export const ZONE_PATHS = {
  witness: "/witness",
  invoices: "/invoices",
  dba: "/witness/dba",
} as const;

/** The one nav for the site and both apps, in one order, so it never reshuffles between zones. */
export const SITE_NAV = [
  { label: "Home", href: "/" },
  { label: "Agent Witness", href: ZONE_PATHS.witness },
  { label: "Invoice Trail", href: ZONE_PATHS.invoices },
  { label: "Be the DBA", href: ZONE_PATHS.dba },
] as const;

/** The nav entry a full same-site path belongs to; the most specific prefix wins. */
export function navCurrent(path: string | null | undefined): string | undefined {
  if (path === null || path === undefined) return undefined;
  if (path === "/") return "/";
  const inside = (base: string) => path === base || path.startsWith(`${base}/`);
  if (inside(ZONE_PATHS.dba)) return ZONE_PATHS.dba;
  if (inside(ZONE_PATHS.witness)) return ZONE_PATHS.witness;
  if (inside(ZONE_PATHS.invoices)) return ZONE_PATHS.invoices;
  return undefined;
}
