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

/** Best effort: a blocked store is ignored. */
export function writeTheme(theme: ThemeName): void {
  try {
    localStorage.setItem(THEME_KEY, theme);
  } catch {
    // storage unavailable; the choice lasts for this page only
  }
}
