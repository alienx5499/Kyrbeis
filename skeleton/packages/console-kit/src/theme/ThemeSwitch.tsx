"use client";
import { useEffect, useState } from "react";
import { ThemeIcon } from "../shapes/ThemeIcons.js";
import type { ThemeName } from "../theme.js";
import { nextTheme, themeLabel } from "./cycle.js";
import { announceTheme, isThemeName, readTheme, THEME_EVENT, writeTheme } from "./storage.js";

/** One icon button that cycles light, dark, auto. Auto is stored as `system`. */
export function ThemeSwitch() {
  const [theme, setTheme] = useState<ThemeName>("system");
  useEffect(() => {
    setTheme(readTheme());
    const onChange = (event: Event) => {
      const next = (event as CustomEvent<unknown>).detail;
      if (isThemeName(next)) setTheme(next);
    };
    window.addEventListener(THEME_EVENT, onChange);
    return () => window.removeEventListener(THEME_EVENT, onChange);
  }, []);
  const cycle = () => {
    const next = nextTheme(theme);
    setTheme(next);
    writeTheme(next);
    document.documentElement.dataset.theme = next;
    announceTheme(next);
  };
  const label = themeLabel(theme);
  return (
    <button
      type="button"
      className="kk-theme-button"
      aria-label={label}
      title={label}
      onClick={cycle}
    >
      <ThemeIcon theme={theme} />
    </button>
  );
}
