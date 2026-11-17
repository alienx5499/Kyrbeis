import { BASE_PATH } from "./basePath.js";

export interface NavItem {
  label: string;
  href: string;
}

/**
 * The proof area (id="verify") exists only on the invoice page, so Verify is listed only there.
 * `pathname` is the app's own path, without the Base_Path. Links to the other app are same-site paths.
 */
export function navFor(pathname: string | null | undefined): NavItem[] {
  const onInvoice = (pathname ?? "").startsWith("/invoices/");
  return [
    { label: "Invoices", href: BASE_PATH },
    ...(onInvoice ? [{ label: "Verify", href: "#verify" }] : []),
    { label: "Be the DBA", href: "/witness/dba" },
    { label: "Agent Witness", href: "/witness" },
  ];
}
