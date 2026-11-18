"use client";
import { SiteHeader } from "@kyrbeis/console-kit";
import { usePathname } from "next/navigation";
import { BASE_PATH, withBase } from "../lib/basePath.js";
import { navFor } from "../lib/nav.js";

export function AppHeader() {
  const path = usePathname();
  const current = path === null ? undefined : withBase(path);
  return (
    <SiteHeader app="Invoice Trail" assetBase={BASE_PATH} nav={navFor(path)} current={current} />
  );
}
