import { Button, Mark, Plate } from "@kyrbeis/console-kit";
import { withBase } from "../../lib/basePath.js";
import { ArtImage } from "../ArtImage.js";

/** Section 3: invites the visitor to the sandbox flow (D8.8). No data; every word is fixed copy. */
export function TamperTeaser() {
  return (
    <section className="kk-section kk-split" aria-labelledby="tamper-title">
      <Plate caption="One row, changed in red ink." tilt="right">
        <ArtImage name="tamper" sizes="(min-width: 900px) 520px, 100vw" />
      </Plate>
      <div>
        <h2 id="tamper-title">Try to rewrite history.</h2>
        <p>
          Be the database admin. Change one row on a sandbox copy, straight in Postgres, the way a
          real insider would.
        </p>
        <div className="kk-card kk-card-alarm kk-scar">
          <p className="kk-note">A sample scar</p>
          <p className="kk-scar-row">
            <Mark kind="tampered">
              <span className="mono">amount: 1200</span>
            </Mark>
            <span className="mono">amount: 9000</span>
          </p>
          <p className="kk-scar-row">hash no longer fits</p>
        </div>
        <p>
          The record shows the scar at the exact line you changed, and every proof above it fails.
        </p>
        <Button variant="danger" href={withBase("/dba")}>
          Be the DBA
        </Button>
      </div>
    </section>
  );
}
