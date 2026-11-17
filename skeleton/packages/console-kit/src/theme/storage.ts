import type { ThemeName } from "../theme.js";
import { THEME_KEY } from "./boot.js";

export function isThemeName(value: unknown): value is ThemeName {
  return value === "light" || value === "dark" || value === "system";
}

/** Stored choice, or `system` when storage is blocked, empty or holds anything else. */
export function readTheme(): ThemeName {
  try {
    const value = localStorage.getItem(THEME_KEY);
    return isThemeName(value) ? value : "system";
  } catch {
    return "system";
  }
}

export const THEME_EVENT = "kyrbeis-theme-change";

/** Tells every ThemeSwitch on the page which theme was chosen, even when storage is blocked. */
export function announceTheme(theme: ThemeName): void {
  window.dispatchEvent(new CustomEvent(THEME_EVENT, { detail: theme }));
}

/** Best effort: a blocked store is ignored. */
export function writeTheme(theme: ThemeName): void {
  try {
    localStorage.setItem(THEME_KEY, theme);
  } catch {
    // storage unavailable; the choice lasts for this page only
  }
}
