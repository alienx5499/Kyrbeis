import { type Brand, BUILT_WITH } from "./brands.js";
import { FooterPumpkins } from "./FooterPumpkins.js";

/** A brand's mark: one path in its colour (or the text colour), Kiro's tile of coloured shapes, or a raster icon. */
function BrandMark({ brand: b, assetBase }: { brand: Brand; assetBase: string }) {
  if (b.image !== undefined)
    return <img src={`${assetBase}/${b.image}`} width={16} height={16} alt="" />;
  if (b.path === undefined && b.shapes === undefined) return null;
  const [, , w = "24", h = "24"] = (b.viewBox ?? "0 0 24 24").split(" ");
  return (
    <svg
      viewBox={b.viewBox ?? "0 0 24 24"}
      width="16"
      height="16"
      aria-hidden="true"
      focusable="false"
    >
      {b.tile === undefined ? null : (
        <rect width={w} height={h} rx={Number(w) * 0.22} fill={b.tile} />
      )}
      {b.path === undefined ? null : (
        <path
          className={b.liftInDark ? "kk-mark-lift" : undefined}
          d={b.path}
          fill={b.color ?? "currentColor"}
        />
      )}
      {(b.shapes ?? []).map((s) => (
        <path key={s.fill} d={s.d} fill={s.fill} />
      ))}
    </svg>
  );
}

export const SOURCE_URL = "https://github.com/alienx5499/Kyrbeis";
const LICENSE_URL = `${SOURCE_URL}/blob/main/LICENSE`;
/** The credits in two even rows of six. */
const ROWS = [BUILT_WITH.slice(0, 6), BUILT_WITH.slice(6)];

export interface FooterProps {
  howItWorksHref?: string;
  /** Where the zone serves /public files from (its basePath); empty at the site root. */
  assetBase?: string;
}

/** The shared footer of every page (N11): what Kyrbeis is built with, then how it works, source and licence. */
export function Footer({ howItWorksHref = "/#how-it-works", assetBase = "" }: FooterProps) {
  return (
    <footer className="kk-footer">
      <FooterPumpkins assetBase={assetBase} />
      <div className="kk-footer-inner">
        <section className="kk-built-with" aria-labelledby="kk-built-with-title">
          <h2 id="kk-built-with-title" className="kk-built-with-title">
            Built with
          </h2>
          <ul className="kk-brand-list">
            {ROWS.map((row) => (
              <li key={row[0]?.name}>
                <ul className="kk-brand-row">
                  {row.map((b) => (
                    <li key={b.name}>
                      <a
                        className="kk-brand-chip"
                        href={b.href}
                        title={b.use}
                        target="_blank"
                        rel="noopener noreferrer"
                      >
                        <BrandMark brand={b} assetBase={assetBase} />
                        <span>{b.name}</span>
                      </a>
                    </li>
                  ))}
                </ul>
              </li>
            ))}
          </ul>
        </section>
        <nav aria-label="Footer" className="kk-footer-nav">
          <a className="kk-footer-link" href={howItWorksHref}>
            How it works
          </a>
          <a className="kk-footer-link" href={SOURCE_URL} rel="noopener noreferrer">
            Source on GitHub
          </a>
          <a className="kk-footer-link" href={LICENSE_URL} rel="noopener noreferrer">
            MIT licence
          </a>
        </nav>
      </div>
    </footer>
  );
}
