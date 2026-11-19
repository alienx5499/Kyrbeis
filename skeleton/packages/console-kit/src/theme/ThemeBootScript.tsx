"use client";
import { themeBootScript } from "./boot.js";

/**
 * The theme boot script, first in `<head>`. Executable in the server HTML so the theme is set
 * before paint; `text/plain` when React renders it in the browser, so it never runs twice and
 * React does not warn. The only raw HTML in the Kit, and it is a constant.
 */
export function ThemeBootScript() {
  return (
    <script
      type={typeof window === "undefined" ? "text/javascript" : "text/plain"}
      suppressHydrationWarning
      // biome-ignore lint/security/noDangerouslySetInnerHtml: a constant string from boot.ts, never data
      dangerouslySetInnerHTML={{ __html: themeBootScript }}
    />
  );
}
