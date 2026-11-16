import { Button, Plate } from "@kyrbeis/console-kit";
import { ArtImage } from "../components/ArtImage.js";

/** The 404 page: text on top, the not-found Plate anchored to the bottom (D13.8). */
export default function NotFound() {
  return (
    <div className="kk-home kk-notfound">
      <div className="kk-notfound-text">
        <h1>404: nothing is written here.</h1>
        <p>This page is not in the ledger. Try the home page.</p>
        <Button href="/">Back to the home page</Button>
      </div>
      <div className="kk-notfound-art">
        <Plate caption="An empty shelf.">
          <ArtImage name="not-found" sizes="(min-width: 900px) 720px, 100vw" />
        </Plate>
      </div>
    </div>
  );
}
