// Route loading cards wait before showing, so fast pages never flash them; action spinners show at once.
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { LoadingView } from "../src/index.js";
import { styles } from "../src/styles.js";

describe("LoadingView delay", () => {
  it("marks a delayed loading view and fades it in only after the loader delay", () => {
    expect(renderToStaticMarkup(<LoadingView delayed />)).toContain(
      'class="kk-card kk-state kk-state-delayed"',
    );
    expect(renderToStaticMarkup(<LoadingView />)).toContain('class="kk-card kk-state"');
    expect(styles).toMatch(/\.kk-state-delayed\{animation:kk-state-in [^}]*400ms both\}/);
  });
});
