/** Root, type, links, focus ring, skip link, paper grain and page width (D2, D4.9, D15). */
export const baseCss = `
body,.kk-root{background-color:var(--color-bg);background-image:radial-gradient(color-mix(in srgb,var(--color-text) 6%,transparent) 1px,transparent 1.6px),radial-gradient(color-mix(in srgb,var(--color-text) 4%,transparent) 1px,transparent 1.6px);background-size:7px 7px,11px 11px;background-position:0 0,3px 5px}
body{margin:0}
.kk-root{color:var(--color-text);font-family:var(--font-body,"Comic Sans MS",cursive);font-size:18px;line-height:1.5;min-height:100%}
.kk-root *,.kk-root *::before,.kk-root *::after{box-sizing:border-box}
.kk-root h1,.kk-root h2,.kk-root h3{font-family:var(--font-heading,"Comic Sans MS",cursive);font-weight:400;margin:0 0 var(--space-3);line-height:1.2}
.kk-root h1{font-size:2.4rem}
.kk-root h2{font-size:1.9rem}
.kk-root h3{font-size:1.25rem}
@media (min-width:640px){.kk-root h1{font-size:3.1rem}}
.kk-root p{margin:0 0 var(--space-3)}
.kk-root ul,.kk-root ol{list-style:none;margin:0;padding:0}
.kk-root a{color:var(--color-blue);text-decoration:underline;text-underline-offset:3px}
.kk-root a:hover{text-decoration-thickness:2px}
.kk-root code,.mono{font-family:var(--font-mono,ui-monospace,"SF Mono",Menlo,Consolas,monospace);font-size:0.85em;overflow-wrap:anywhere;word-break:normal}
.hex{font-family:var(--font-mono,ui-monospace,"SF Mono",Menlo,Consolas,monospace);font-size:0.85em;overflow-wrap:anywhere;word-break:normal}
:focus-visible{outline:3px solid var(--color-focus);outline-offset:2px}
.kk-root .kk-skip{position:absolute;left:var(--space-2);top:var(--space-2);z-index:10;clip-path:inset(50%);width:1px;height:1px;overflow:hidden;white-space:nowrap;background:var(--color-surface);color:var(--color-text);border:2px solid var(--color-border);padding:var(--space-2) var(--space-3);text-decoration:none}
.kk-root .kk-skip:focus{clip-path:none;width:auto;height:auto;overflow:visible}
.kk-page{max-width:68rem;margin-inline:auto;width:100%}
.kk-main{padding:var(--space-4)}
.sr-only{position:absolute;width:1px;height:1px;margin:-1px;padding:0;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0}
`;
