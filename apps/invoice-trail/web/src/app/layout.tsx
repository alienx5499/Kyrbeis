import { ThemeScope, themeBootScript } from "@kyrbeis/console-kit";
import type { ReactNode } from "react";
import { AppHeader } from "../components/AppHeader.js";
import { body, heading, mono } from "./fonts";

export const metadata = {
  title: "Invoice Trail",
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
        <script dangerouslySetInnerHTML={{ __html: themeBootScript }} />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
      </head>
      <body>
        <ThemeScope theme="system">
          <AppHeader />
          <main id="main" className="kk-page">
            {children}
          </main>
        </ThemeScope>
      </body>
    </html>
  );
}
