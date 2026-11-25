import { ZONE_PATHS } from "@kyrbeis/console-kit/zones";

/** Where this app lives on the one public address (H13); next.config.ts reads it as `basePath`. */
export const BASE_PATH = ZONE_PATHS.invoices;

/** An in-app path as a browser must request it: `/` is the app's root, others get the prefix. */
export function withBase(path: string): string {
  return path === "/" ? BASE_PATH : `${BASE_PATH}${path}`;
}
