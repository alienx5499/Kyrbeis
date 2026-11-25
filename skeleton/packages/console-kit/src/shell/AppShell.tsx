import type { ReactNode } from "react";
import { Footer } from "../footer/Footer.js";
import { Halloween } from "../halloween/Halloween.js";
import { PageLoader } from "../loader/Loader.js";
import { ThemeScope } from "../theme.js";

export interface AppShellProps {
  /** The zone's basePath, for loader, lantern and footer art ("" for the site). */
  assetBase: string;
  /** The zone's header (it reads the current path, which the Kit cannot). */
  header: ReactNode;
  children?: ReactNode;
}

/** Everything inside `<body>` that every zone shares. */
export function AppShell({ assetBase, header, children }: AppShellProps) {
  return (
    <ThemeScope theme="system">
      <PageLoader assetBase={assetBase} />
      <Halloween assetBase={assetBase} />
      {header}
      <main id="main" className="kk-page kk-main">
        {children}
      </main>
      <Footer assetBase={assetBase} />
    </ThemeScope>
  );
}
