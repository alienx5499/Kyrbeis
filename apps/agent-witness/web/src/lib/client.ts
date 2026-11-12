import { createApiClient, type ApiClient } from "@kyrbeis/console-kit";

/** Read-only client: console-kit issues GET requests only and sends no credentials. */
export function createClient(baseUrl: string, fetchImpl: typeof fetch): ApiClient {
  return createApiClient(baseUrl, fetchImpl);
}
