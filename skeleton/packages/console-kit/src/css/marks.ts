/** The four pen marks, one meaning each (D3). Colour is never the only signal: Mark adds a word. */
export const marksCss = `
.kk-mark-sealed{background-image:linear-gradient(transparent 15%,var(--color-amber) 15%,var(--color-amber) 90%,transparent 90%);border-radius:3px 8px 4px 9px;padding:0 0.25em;color:var(--color-text);-webkit-box-decoration-break:clone;box-decoration-break:clone}
.kk-mark-waiting{color:var(--color-blue);font-style:italic}
.kk-mark-tampered{display:inline-block;color:var(--color-muted-text);text-decoration:line-through;text-decoration-color:var(--color-red);text-decoration-thickness:3px;transform:rotate(-1.5deg)}
.kk-mark-verified{color:var(--color-text);display:inline-flex;align-items:center;gap:0.3em}
.kk-tick{width:1.1em;height:1.1em;flex:none;fill:none;stroke:var(--color-blue);stroke-width:2.6;stroke-linecap:round;stroke-linejoin:round}
.kk-legend{display:flex;flex-wrap:wrap;gap:var(--space-2) var(--space-4);margin:0 0 var(--space-3);font-size:0.9rem;color:var(--color-muted-text)}
.kk-legend li{display:inline-flex;align-items:center;gap:0.4em}
`;
