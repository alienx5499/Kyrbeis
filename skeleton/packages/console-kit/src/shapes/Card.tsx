import type { ReactNode } from "react";

/** A sketched card; the alarm tone is the one red-bordered box (D6.4). */
export function Card({
  tone = "paper",
  children,
}: {
  tone?: "paper" | "alarm";
  children?: ReactNode;
}) {
  return <div className={tone === "alarm" ? "kk-card kk-card-alarm" : "kk-card"}>{children}</div>;
}
