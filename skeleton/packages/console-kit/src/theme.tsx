import type { ReactNode } from "react";
import { styles } from "./styles.js";

export type ThemeName = "light" | "dark" | "system";

export interface ThemeScopeProps {
  theme?: ThemeName;
  children?: ReactNode;
}

/** Sets `data-theme` only when given one (otherwise inherits from <html>) and carries the stylesheet. Colours come from CSS variables only. */
export function ThemeScope({ theme, children }: ThemeScopeProps) {
  return (
    <div className="kk-root" data-theme={theme}>
      <style>{styles}</style>
      {children}
    </div>
  );
}
