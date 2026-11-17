import { ThemeScope, themeBootScript } from "@kyrbeis/console-kit";
import type { ReactNode } from "react";
import { AppHeader } from "../components/AppHeader.js";
import { BASE_PATH } from "../lib/basePath.js";
import { body, heading, mono } from "./fonts";

export const metadata = {
  title: "Invoice Trail",
  icons: [
    { url: `${BASE_PATH}/art/logo-mark-ink-32.png`, media: "(prefers-color-scheme: light)" },
    { url: `${BASE_PATH}/art/logo-mark-32.png`, media: "(prefers-color-scheme: dark)" },
  ],
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html
      lang="en"
      suppressHydrationWarning
      className={`${heading.variable} ${body.variable} ${mono.variable}`}
    >
      <head>
        {/* biome-ignore lint/security/noDangerouslySetInnerHtml: themeBootScript is a fixed constant from console-kit and must run before first paint to avoid a theme flash */}
        <script dangerouslySetInnerHTML={{ __html: themeBootScript }} />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
      </head>
      <body>
        <ThemeScope theme="system">
          <AppHeader />
          <main id="main" className="kk-page kk-main">
            {children}
          </main>
        </ThemeScope>
      </body>
    </html>
  );
}
