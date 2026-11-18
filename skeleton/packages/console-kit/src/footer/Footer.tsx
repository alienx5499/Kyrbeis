export const SOURCE_URL = "https://github.com/alienx5499/Kyrbeis";

export interface FooterProps {
  /** The site root. Plain anchors are not prefixed by a basePath, so "/" reaches the site from every app. */
  homeHref?: string;
  howItWorksHref?: string;
}

/** The shared footer of every page (N11): Kyrbeis, how it works, source. */
export function Footer({ homeHref = "/", howItWorksHref = "/#how-it-works" }: FooterProps) {
  return (
    <footer className="kk-footer">
      <nav aria-label="Footer" className="kk-footer-nav">
        <a className="kk-footer-link" href={homeHref}>
          Kyrbeis
        </a>
        <a className="kk-footer-link" href={howItWorksHref}>
          How it works
        </a>
        <a className="kk-footer-link" href={SOURCE_URL} rel="noopener noreferrer">
          Source
        </a>
      </nav>
    </footer>
  );
}
