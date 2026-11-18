import { ZONE_PATHS } from "@kyrbeis/console-kit";
import { BASE_PATH } from "./basePath.js";

/** Same-site paths: this app under its Base_Path, the other app by its own (H13.5). */
export const NAV = [
  { label: "Record", href: BASE_PATH },
  { label: "Verify", href: `${BASE_PATH}#verify` },
  { label: "Be the DBA", href: `${BASE_PATH}/dba` },
  { label: "Invoice Trail", href: ZONE_PATHS.invoices },
];
