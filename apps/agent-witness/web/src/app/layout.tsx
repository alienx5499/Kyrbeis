import type { ReactNode } from "react";
import { ThemeScope } from "@kyrbeis/console-kit";

export const metadata = { title: "Agent Witness" };

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <head>
        <meta name="viewport" content="width=device-width, initial-scale=1" />
      </head>
      <body style={{ margin: 0 }}>
        <ThemeScope theme="system">
          <main style={{ padding: 12, minWidth: 0 }}>
            <h1>Agent Witness</h1>
            {children}
          </main>
        </ThemeScope>
      </body>
    </html>
  );
}
