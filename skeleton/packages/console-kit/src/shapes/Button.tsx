import type { AnchorHTMLAttributes, ButtonHTMLAttributes } from "react";

export type ButtonVariant = "primary" | "secondary" | "danger" | "ghost";

type Own = { variant?: ButtonVariant };
export type ButtonProps = Own &
  (
    | ({ href: string } & AnchorHTMLAttributes<HTMLAnchorElement>)
    | ({ href?: undefined } & ButtonHTMLAttributes<HTMLButtonElement>)
  );

/** A hand-drawn button; with an `href` it is a link that looks the same. */
export function Button(props: ButtonProps) {
  const { variant = "primary", className: _c, ...rest } = props;
  const className = `kk-btn kk-btn-${variant}`;
  if (typeof rest.href === "string") {
    return <a {...(rest as AnchorHTMLAttributes<HTMLAnchorElement>)} className={className} />;
  }
  const { type = "button", ...btn } = rest as ButtonHTMLAttributes<HTMLButtonElement>;
  return <button {...btn} type={type} className={className} />;
}
