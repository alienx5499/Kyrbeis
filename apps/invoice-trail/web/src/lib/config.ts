export interface WebConfig {
  apiUrl: string;
  ledgerId: string;
}

/** Reads only the API URL and the ledger id. Nothing else is read from the environment. */
export function readConfig(env: Record<string, string | undefined>): WebConfig {
  return {
    apiUrl: env["KYRBEIS_API_URL"] ?? "",
    ledgerId: env["INVOICE_TRAIL_LEDGER_ID"] ?? "",
  };
}
