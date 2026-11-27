"use client";
import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { BatSwarm } from "../halloween/BatSwarm.js";
import { ThemeIcon } from "../shapes/ThemeIcons.js";
import type { ThemeName } from "../theme.js";
import { announceTheme, isThemeName, readTheme, THEME_EVENT, writeTheme } from "./storage.js";
import { useThemeTransition } from "./useThemeTransition.js";

const DARK_QUERY = "(prefers-color-scheme: dark)";

function systemDark(): boolean {
  return typeof window.matchMedia === "function" && window.matchMedia(DARK_QUERY).matches;
}

/** One button that flips day and night. Until the first click, the page follows the system (stored as `system`). */
export function ThemeSwitch({ assetBase = "" }: { assetBase?: string }) {
  const { swarm, corner, preload, run } = useThemeTransition(assetBase);
  const [theme, setTheme] = useState<ThemeName>("system");
  const [dark, setDark] = useState(false);
  useEffect(() => {
    setTheme(readTheme());
    setDark(systemDark());
    const onChange = (event: Event) => {
      const next = (event as CustomEvent<unknown>).detail;
      if (isThemeName(next)) setTheme(next);
    };
    window.addEventListener(THEME_EVENT, onChange);
    const media = typeof window.matchMedia === "function" ? window.matchMedia(DARK_QUERY) : null;
    const onSystem = () => setDark(systemDark());
    media?.addEventListener("change", onSystem);
    return () => {
      window.removeEventListener(THEME_EVENT, onChange);
      media?.removeEventListener("change", onSystem);
    };
  }, []);
  const shown = theme === "system" ? (dark ? "dark" : "light") : theme;
  const next = shown === "dark" ? "light" : "dark";
  const applyTheme = (name: ThemeName) => {
    setTheme(name);
    writeTheme(name);
    document.documentElement.dataset.theme = name;
    announceTheme(name);
  };
  const flip = () => run(() => applyTheme(next));
  const label = next === "dark" ? "Switch to night theme" : "Switch to day theme";
  return (
    <>
      <button
        type="button"
        className="kk-theme-button"
        aria-label={label}
        title={label}
        onClick={flip}
        onPointerEnter={preload}
        onFocus={preload}
      >
        <ThemeIcon theme={shown} />
      </button>
      {swarm
        ? createPortal(<BatSwarm assetBase={assetBase} corner={corner} />, document.body)
        : null}
    </>
  );
}
