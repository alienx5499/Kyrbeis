// Public URL of the other app; empty or unset means its link is left out.
const invoiceTrail = process.env.NEXT_PUBLIC_INVOICE_TRAIL_URL ?? "";

export const NAV = [
  { label: "Record", href: "/" },
  { label: "Verify", href: "/#verify" },
  { label: "Be the DBA", href: "/dba" },
  ...(invoiceTrail === "" ? [] : [{ label: "Invoice Trail", href: invoiceTrail }]),
];
