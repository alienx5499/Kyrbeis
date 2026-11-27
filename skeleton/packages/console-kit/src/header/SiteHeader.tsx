import type { ReactNode } from "react";
import { ThemeSwitch } from "../theme/ThemeSwitch.js";

export interface SiteHeaderProps {
  /** The app beside the brand; leave out when the page is the brand itself. */
  app?: string;
  /** Extra content after the mark; the mark itself is always drawn. */
  logo?: ReactNode;
  /** Where the app serves /public files from (its basePath); empty at the site root. */
  assetBase?: string;
  nav: readonly { label: string; href: string }[];
  /** Path of the current page; its link gets aria-current and the wavy red underline. */
  current?: string;
  /** One empty slot for later decorations (D7.9). */
  decor?: ReactNode;
}

function NavLinks({ nav, current }: Pick<SiteHeaderProps, "nav" | "current">) {
  return (
    <>
      {nav.map((item) => {
        const here = item.href === current;
        return (
          <a
            key={item.href}
            className={here ? "kk-nav-link kk-current" : "kk-nav-link"}
            href={item.href}
            aria-current={here ? "page" : undefined}
          >
            {item.label}
          </a>
        );
      })}
    </>
  );
}

/** Sticky header, at least 56 px tall, wrapping rather than overflowing. The theme switch sits in the menu below 640 px. Server-safe: the narrow-screen menu is a <details>, no JS. */
export function SiteHeader({ app, logo, assetBase = "", nav, current, decor }: SiteHeaderProps) {
  return (
    <header className="kk-header">
      <a className="kk-skip" href="#main">
        Skip to content
      </a>
      <div className="kk-header-brand">
        <a className="kk-header-home" href="/" aria-label="Kyrbeis home">
          <span className="kk-header-logo">
            <img
              className="kk-mark-dark"
              src={`${assetBase}/header-mark.png`}
              height={40}
              width={24}
              alt=""
            />
            <img
              className="kk-mark-ink"
              src={`${assetBase}/header-mark-ink.png`}
              height={40}
              width={24}
              alt=""
            />
            {logo}
          </span>
          <span className="kk-header-name">Kyrbeis</span>
        </a>
        {app === undefined ? null : (
          <a className="kk-header-app" href={`${assetBase}/`}>
            {app}
          </a>
        )}
      </div>
      <nav className="kk-nav" aria-label="Main">
        <NavLinks nav={nav} current={current} />
      </nav>
      <details className="kk-menu">
        <summary className="kk-menu-button">Menu</summary>
        <nav className="kk-menu-list" aria-label="Menu">
          <NavLinks nav={nav} current={current} />
          <ThemeSwitch assetBase={assetBase} />
        </nav>
      </details>
      <div className="kk-header-theme">
        <ThemeSwitch assetBase={assetBase} />
      </div>
      <div className="kk-header-decor">{decor}</div>
    </header>
  );
}
