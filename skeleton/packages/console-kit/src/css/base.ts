/** Root, type, links, focus ring, skip link, paper grain and page width (D2, D4.9, D15). */
export const baseCss = `
body,.kk-root{background-color:var(--color-bg);background-image:radial-gradient(color-mix(in srgb,var(--color-text) 6%,transparent) 1px,transparent 1.6px),radial-gradient(color-mix(in srgb,var(--color-text) 4%,transparent) 1px,transparent 1.6px);background-size:7px 7px,11px 11px;background-position:0 0,3px 5px}
body{margin:0}
html,body{overscroll-behavior-y:none}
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
/* Plain text links and nav links: a solid line at rest, a hand-drawn scribble on hover (motion in css/motion.ts). */
.kk-root a:not([class]){position:relative;display:inline-block;text-decoration-thickness:2px;text-decoration-color:currentColor}
.kk-root a:not([class])::after,.kk-root .kk-nav .kk-nav-link::after,.kk-root .kk-footer-link::after{content:"";position:absolute;left:-2%;right:-2%;bottom:-0.35em;height:0.75em;background:var(--color-red);mask:url("data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20viewBox='0%200%20100%2012'%20preserveAspectRatio='none'%3E%3Cg%20fill='none'%20stroke='black'%20stroke-width='1.6'%20stroke-linecap='round'%20vector-effect='non-scaling-stroke'%3E%3Cpath%20vector-effect='non-scaling-stroke'%20d='M1%207%20C%2014%203,%2026%2010,%2040%206%20S%2066%203,%2079%207%20S%2094%209,%2099%204'/%3E%3Cpath%20vector-effect='non-scaling-stroke'%20d='M4%2010%20C%2030%208,%2062%2011,%2097%208'/%3E%3C/g%3E%3C/svg%3E") center/100% 100% no-repeat;-webkit-mask:url("data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20viewBox='0%200%20100%2012'%20preserveAspectRatio='none'%3E%3Cg%20fill='none'%20stroke='black'%20stroke-width='1.6'%20stroke-linecap='round'%20vector-effect='non-scaling-stroke'%3E%3Cpath%20vector-effect='non-scaling-stroke'%20d='M1%207%20C%2014%203,%2026%2010,%2040%206%20S%2066%203,%2079%207%20S%2094%209,%2099%204'/%3E%3Cpath%20vector-effect='non-scaling-stroke'%20d='M4%2010%20C%2030%208,%2062%2011,%2097%208'/%3E%3C/g%3E%3C/svg%3E") center/100% 100% no-repeat;clip-path:inset(0 100% 0 0);pointer-events:none}
.kk-root code,.mono{font-family:var(--font-mono,ui-monospace,"SF Mono",Menlo,Consolas,monospace);font-size:0.85em;overflow-wrap:anywhere;word-break:normal}
.hex{font-family:var(--font-mono,ui-monospace,"SF Mono",Menlo,Consolas,monospace);font-size:0.85em;overflow-wrap:anywhere;word-break:normal}
:focus-visible{outline:3px solid var(--color-focus);outline-offset:2px}
.kk-root .kk-skip{position:absolute;left:var(--space-2);top:var(--space-2);z-index:10;clip-path:inset(50%);width:1px;height:1px;overflow:hidden;white-space:nowrap;background:var(--color-surface);color:var(--color-text);border:2px solid var(--color-border);padding:var(--space-2) var(--space-3);text-decoration:none}
.kk-root .kk-skip:focus{clip-path:none;width:auto;height:auto;overflow:visible}
.kk-page{max-width:68rem;margin-inline:auto;width:100%}
.kk-main{padding:var(--space-4);min-height:calc(100svh - 56px)}
.sr-only{position:absolute;width:1px;height:1px;margin:-1px;padding:0;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0}
`;
