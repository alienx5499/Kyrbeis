import type { ReactNode } from "react";

/** A picture in a taped frame with a short handwritten caption under it. */
export function Plate({
  caption,
  tilt = "left",
  children,
}: {
  caption: string;
  tilt?: "left" | "right";
  children?: ReactNode;
}) {
  return (
    <figure className={tilt === "right" ? "kk-plate kk-plate-right" : "kk-plate"}>
      {children}
      <figcaption>{caption}</figcaption>
    </figure>
  );
}
