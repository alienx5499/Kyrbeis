import { AppShell, ThemeBootScript } from "@kyrbeis/console-kit";
import { Analytics } from "@vercel/analytics/next";
import type { ReactNode } from "react";
import { AppHeader } from "../components/AppHeader.js";
import { BASE_PATH } from "../lib/basePath.js";
import { body, heading, mono } from "./fonts";

export const metadata = {
  title: "Invoice Trail",
  icons: [
    { url: `${BASE_PATH}/art/logo-mark-ink-256.png`, media: "(prefers-color-scheme: light)" },
    { url: `${BASE_PATH}/art/logo-mark-256.png`, media: "(prefers-color-scheme: dark)" },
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
        <ThemeBootScript />
      </head>
      <body>
        <AppShell assetBase={BASE_PATH} header={<AppHeader />}>
          {children}
        </AppShell>
        <Analytics />
      </body>
    </html>
  );
}
