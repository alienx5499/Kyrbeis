"use client";
import { SiteHeader } from "@kyrbeis/console-kit";
import { usePathname } from "next/navigation";
import { NAV } from "../lib/nav.js";

export function AppHeader() {
  const current = usePathname() ?? undefined;
  return <SiteHeader nav={NAV} current={current} />;
}
