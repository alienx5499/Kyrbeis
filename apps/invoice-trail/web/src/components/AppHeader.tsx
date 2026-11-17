"use client";
import { SiteHeader } from "@kyrbeis/console-kit";
import { usePathname } from "next/navigation";
import { withBase } from "../lib/basePath.js";
import { navFor } from "../lib/nav.js";
import { ArtImage } from "./ArtImage.js";

/** Ink mark on the light theme, light mark on the dark theme; CSS shows one (D15.7). */
function Logo() {
  return (
    <>
      <ArtImage name="logo-mark-ink-32" sizes="26px" className="kk-logo-light" />
      <ArtImage name="logo-mark-32" sizes="26px" className="kk-logo-dark" />
    </>
  );
}

export function AppHeader() {
  const path = usePathname();
  const current = path === null ? undefined : withBase(path);
  return <SiteHeader app="Invoice Trail" logo={<Logo />} nav={navFor(path)} current={current} />;
}
