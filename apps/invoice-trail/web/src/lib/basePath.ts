/** Where this app lives on the one public address (H13). Must equal `basePath` in next.config.ts. */
export const BASE_PATH = "/invoices";

/** An in-app path as a browser must request it: `/` is the app's root, others get the prefix. */
export function withBase(path: string): string {
  return path === "/" ? BASE_PATH : `${BASE_PATH}${path}`;
}
