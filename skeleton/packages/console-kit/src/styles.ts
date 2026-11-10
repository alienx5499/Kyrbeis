import { dark, light, tokensToCss } from "./tokens.js";

const lightCss = tokensToCss(light);
const darkCss = tokensToCss(dark);

/** One stylesheet: token blocks first, then rules that use var(--…) only. */
export const styles = `
:root{${lightCss}}
[data-theme="light"]{${lightCss}}
[data-theme="dark"]{${darkCss}}
@media (prefers-color-scheme: dark){[data-theme="system"]{${darkCss}}}
[data-theme="system"]{color-scheme:light dark}
.kk-root{background:var(--color-bg);color:var(--color-text);font-family:var(--font-body);font-size:var(--font-size-md);line-height:1.5;padding:var(--space-4)}
.kk-root *,.kk-root *::before,.kk-root *::after{box-sizing:border-box}
.kk-root h1,.kk-root h2,.kk-root h3{margin:0 0 var(--space-3);line-height:1.25}
.kk-root h2{font-size:var(--font-size-lg)}
.kk-root h3{font-size:var(--font-size-md)}
.kk-root p{margin:0 0 var(--space-3)}
.kk-root ul,.kk-root ol{list-style:none;margin:0;padding:0}
.card{background:var(--color-surface);border:1px solid var(--color-border);border-radius:var(--radius-md);padding:var(--space-4);margin-bottom:var(--space-3)}
.muted{color:var(--color-muted-text)}
.kk-root button{font:inherit;color:inherit;background:var(--color-surface);border:1px solid var(--color-border);border-radius:var(--radius-sm);padding:var(--space-2) var(--space-3);cursor:pointer;min-height:2.5rem;text-align:left}
.kk-root button:hover{border-color:var(--color-muted-text)}
:focus-visible{outline:3px solid var(--color-focus);outline-offset:2px}
.hex{font-family:var(--font-mono);font-size:var(--font-size-sm);overflow-wrap:anywhere;word-break:normal}
.row{display:flex;flex-wrap:wrap;gap:var(--space-2);align-items:center}
.rows>li+li{margin-top:var(--space-2)}
.rows button{width:100%;border-color:transparent}
.current,.ghost{border-radius:var(--radius-md);overflow-wrap:anywhere}
.current{opacity:1;border:1px solid var(--color-border)}
.ghost{opacity:0.6;border:1px dashed var(--color-ghost-border)}
.status{display:inline-flex;align-items:center;gap:var(--space-2);font-weight:600}
.status svg{flex:none;width:1.25em;height:1.25em;fill:none;stroke:currentColor;stroke-width:2}
.status-success,.status-ok{color:var(--color-success-text)}
.status-success svg{stroke:var(--color-success)}
.status-failed{color:var(--color-warning-text)}
.status-failed svg{stroke:var(--color-warning)}
.status-neutral,.status-pending{color:var(--color-muted-text)}
.alarm{border-left:4px solid var(--color-warning)}
.calm{border-left:4px solid var(--color-success)}
.spinner{display:inline-block;width:1rem;height:1rem;border:2px solid var(--color-border);border-top-color:var(--color-focus);border-radius:50%;animation:kk-spin 1s linear infinite}
.sr-only{position:absolute;width:1px;height:1px;margin:-1px;padding:0;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0}
@keyframes kk-spin{to{transform:rotate(360deg)}}
@media (prefers-reduced-motion: reduce){*,*::before,*::after{animation:none !important;transition:none !important}}
`;
