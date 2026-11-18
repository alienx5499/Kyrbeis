/** ProofPath and AnchorBadge (D6.2, D6.3). Variables only; the draw animation lives in css/motion.ts. */
export const proofCss = `
.kk-proof{position:relative}
.kk-proof-steps{list-style:none;margin:0;padding:0 0 0 34px;position:relative}
.kk-root .kk-proof-draw{position:absolute;left:20px;top:28px;bottom:70px;width:4px;overflow:visible}
.kk-root .kk-proof-draw path{fill:none;stroke:var(--color-blue);stroke-width:2.5;stroke-linecap:round;stroke-dasharray:0.02 0.015}
.kk-proof-step{position:relative;padding:var(--space-2) 0;overflow-wrap:anywhere}
.kk-proof-dot{position:absolute;left:-22px;top:14px;width:16px;height:16px;border:2.5px solid var(--color-blue);border-radius:50%;background:var(--color-surface)}
.kk-proof-root .kk-proof-dot{background:var(--color-amber);border-color:var(--color-text)}
.kk-proof-label{font-weight:700;margin-right:var(--space-2)}
.kk-proof-side{color:var(--color-blue);font-style:italic}
.kk-proof-verdict{margin-top:var(--space-3);padding-left:34px;font-family:var(--font-heading,"Comic Sans MS",cursive);font-size:1.15rem}
@media (min-width:900px){.kk-split.kk-split-stretch{align-items:stretch}}
.kk-split-stretch>div{display:flex;flex-direction:column;min-width:0}
.kk-split-stretch>div>.kk-proof{flex:1}
.kk-split-stretch>.kk-anchor{margin-bottom:var(--space-3)}
.kk-anchor{display:inline-block;text-align:center;min-width:180px}
.kk-seal{display:flex;flex-direction:column;align-items:center;gap:var(--space-1);margin-bottom:var(--space-2)}
.kk-seal img{display:block;width:96px;height:96px;object-fit:contain}
.kk-seal-circle{display:block;width:72px;height:72px;border-radius:50%;border:3px solid var(--color-text);box-shadow:3px 3px 0 color-mix(in srgb,var(--color-text) 25%,transparent)}
.kk-seal-wax{background:radial-gradient(circle at 35% 30%,var(--color-red),color-mix(in srgb,var(--color-red) 70%,var(--color-text)))}
.kk-seal-pending{background:var(--color-amber-soft);border-style:dashed}
.kk-block{font-family:var(--font-mono,ui-monospace,monospace);font-size:0.95rem}
`;
