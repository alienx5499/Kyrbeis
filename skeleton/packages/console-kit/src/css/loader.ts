/** The loading screen from the approved mock (N1). Fixed, so it never shifts the layout. Reduced
 * motion is handled by the final prefers-reduced-motion: reduce block of the stylesheet, which
 * switches every animation off; `data-still` then shows the finished logo. */

// The chisel taps 25 times along each line: alternating 1.2deg turns, at rest between lines.
function tapFrames(): string {
  const out: string[] = ["0%{transform:rotate(0deg)}"];
  for (const [from, to] of [
    [6, 24],
    [29, 47],
    [52, 70],
  ] as const) {
    let k = 0;
    for (let p = from; p < to - 0.4; p += 0.7, k++) {
      out.push(`${p.toFixed(1)}%{transform:rotate(${k % 2 === 0 ? "" : "-"}1.2deg)}`);
    }
    out.push(`${to}%{transform:rotate(0deg)}`);
  }
  out.push("100%{transform:rotate(0deg)}");
  return out.join("");
}

const PASS = "5.4s";
const PAUSE = ["ln", "chisel", "tap", "sparks", "seal"]
  .flatMap((c) => [
    `.kk-loader[data-phase="final"] .kk-ldr-${c}`,
    `.kk-loader[data-phase="leaving"] .kk-ldr-${c}`,
  ])
  .join(",");

export const loaderCss = `
.kk-loader{position: fixed;inset:0;z-index:1000;display:grid;place-items:center;align-content:center;gap:8px;background:var(--color-bg);color:var(--color-text);transition:opacity .3s ease,visibility .3s}
.kk-loader[data-phase="leaving"]{opacity:0;visibility:hidden}
.kk-ldr-dk{display:none}
[data-theme="dark"] .kk-ldr-lt{display:none}[data-theme="dark"] .kk-ldr-dk{display:inline}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]) .kk-ldr-lt{display:none}:root:not([data-theme="light"]) .kk-ldr-dk{display:inline}}
.kk-ldr-stage{width:min(300px,72vw);aspect-ratio:824/680}
.kk-ldr-scene{display:block;width:100%;height:100%;overflow:visible}
.kk-ldr-title{margin:0;font-family:var(--font-heading,"Comic Sans MS",cursive);font-size:1.5rem}
.kk-ldr-note{color:var(--color-muted-text)}
.kk-ldr-ln{stroke-dasharray:202;stroke-dashoffset:202;animation:${PASS} linear infinite}
.kk-ldr-l1{animation-name:kk-ln1}.kk-ldr-l2{animation-name:kk-ln2}.kk-ldr-l3{stroke-dasharray:143;stroke-dashoffset:143;animation-name:kk-ln3}
@keyframes kk-ln1{0%,6%{stroke-dashoffset:202}24%,96%{stroke-dashoffset:0;opacity:1}100%{stroke-dashoffset:0;opacity:0}}
@keyframes kk-ln2{0%,29%{stroke-dashoffset:202}47%,96%{stroke-dashoffset:0;opacity:1}100%{stroke-dashoffset:0;opacity:0}}
@keyframes kk-ln3{0%,52%{stroke-dashoffset:143}70%,96%{stroke-dashoffset:0;opacity:1}100%{stroke-dashoffset:0;opacity:0}}
.kk-ldr-chisel{animation:kk-chisel ${PASS} ease-in-out infinite}
@keyframes kk-chisel{0%{transform:translate(0,0)}6%{transform:translate(-143px,-123px);animation-timing-function:linear}24%{transform:translate(59px,-123px)}29%{transform:translate(-143px,-62px);animation-timing-function:linear}47%{transform:translate(59px,-62px)}52%{transform:translate(-143px,0);animation-timing-function:linear}70%,100%{transform:translate(0,0)}}
.kk-ldr-tap{transform-box:view-box;transform-origin:404px 680px;animation:kk-tap ${PASS} linear infinite}
@keyframes kk-tap{${tapFrames()}}
.kk-ldr-sparks{animation:kk-spark ${PASS} steps(1) infinite}
@keyframes kk-spark{0%,6%{opacity:0}7%,24%{opacity:1}25%,29%{opacity:0}30%,47%{opacity:1}48%,52%{opacity:0}53%,96%{opacity:1}97%,100%{opacity:0}}
.kk-ldr-seal{transform-box:view-box;transform-origin:512px 270px;animation:kk-seal ${PASS} cubic-bezier(.3,1.5,.5,1) infinite}
@keyframes kk-seal{0%,74%{transform:translateY(-50px) scale(1.4);opacity:0}82%,96%{transform:none;opacity:1}100%{transform:none;opacity:0}}
${PAUSE}{animation-play-state:paused}
.kk-ldr-halo{transform-box:fill-box;transform-origin:center;animation:kk-blinkhalo var(--kk-blink-dur,2.6s) linear var(--kk-blink-delay,0s) infinite}
.kk-ldr-scene .kk-pk-face{animation:kk-blinkface var(--kk-blink-dur,2.6s) linear var(--kk-blink-delay,0s) infinite}
@keyframes kk-blinkhalo{0%{opacity:.9;transform:scale(1)}9%{opacity:.35;transform:scale(.93)}13%{opacity:1;transform:scale(1.04)}31%{opacity:.85}34%{opacity:.2;transform:scale(.9)}37%{opacity:.95;transform:scale(1.02)}58%{opacity:.8}71%{opacity:.5;transform:scale(.96)}74%{opacity:1;transform:scale(1.05)}88%{opacity:.75}100%{opacity:.9;transform:scale(1)}}
@keyframes kk-blinkface{0%{fill:var(--kk-pk-flame)}9%{fill:var(--kk-pk-ember-1)}13%{fill:var(--kk-pk-flame-hot)}31%{fill:var(--kk-pk-flame)}34%{fill:var(--kk-pk-ember-2)}37%{fill:var(--kk-pk-flame-3)}58%{fill:var(--kk-pk-flame-4)}71%{fill:var(--kk-pk-ember-3)}74%{fill:var(--kk-pk-flame-hot)}88%{fill:var(--kk-pk-flame-4)}100%{fill:var(--kk-pk-flame)}}
.kk-ldr-dots i{font-style:normal;animation:kk-dot 1.2s infinite;opacity:0}
.kk-ldr-dots i:nth-child(2){animation-delay:.2s}.kk-ldr-dots i:nth-child(3){animation-delay:.4s}
@keyframes kk-dot{0%,20%{opacity:0}40%,100%{opacity:1}}
.kk-loader[data-still] .kk-ldr-ln{stroke-dashoffset:0}
.kk-loader[data-still] .kk-ldr-sparks{opacity:0}
.kk-loader[data-still] .kk-ldr-dots i{opacity:1}
`;
