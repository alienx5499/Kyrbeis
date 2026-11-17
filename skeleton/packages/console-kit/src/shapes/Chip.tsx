import type { ButtonHTMLAttributes } from "react";

export type ChipProps = Omit<
  ButtonHTMLAttributes<HTMLButtonElement>,
  "className" | "aria-pressed"
> & { pressed?: boolean };

/** A toggle chip: amber when selected or hovered, dashed and soft when off. */
export function Chip({ pressed = false, type = "button", ...rest }: ChipProps) {
  return <button {...rest} type={type} className="kk-chip" aria-pressed={pressed} />;
}
