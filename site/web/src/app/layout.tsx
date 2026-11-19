import { AppShell, ThemeBootScript } from "@kyrbeis/console-kit";
import type { ReactNode } from "react";
import { AppHeader } from "../components/AppHeader.js";
import { body, heading, mono } from "./fonts";

export const metadata = {
  title: "Kyrbeis",
  icons: [
    { url: "/art/logo-mark-ink-32.png", media: "(prefers-color-scheme: light)" },
    { url: "/art/logo-mark-32.png", media: "(prefers-color-scheme: dark)" },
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
        <AppShell assetBase="" header={<AppHeader />}>
          {children}
        </AppShell>
      </body>
    </html>
  );
}
