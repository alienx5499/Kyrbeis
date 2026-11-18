/** Card, button, chip, plate and step number (D4.1 to D4.8). Variables only; motion lives in css/motion.ts. */
export const shapesCss = `
.kk-card{background:var(--color-surface);border:2px solid var(--color-border);border-radius:255px 14px 225px 14px / 14px 225px 14px 255px;padding:var(--space-4) var(--space-5);box-shadow:3px 4px 0 color-mix(in srgb,var(--color-text) 15%,transparent);margin-bottom:var(--space-3)}
.kk-card-alarm{border-color:var(--color-red);background:var(--color-scar-bg)}
.kk-root .kk-btn{display:inline-flex;align-items:center;justify-content:center;gap:var(--space-2);min-height:44px;padding:var(--space-2) var(--space-4);font:inherit;font-weight:700;text-align:center;text-decoration:none;cursor:pointer;background:var(--color-surface);color:var(--color-text);border:2.5px solid var(--color-border);border-radius:18px 6px 16px 8px / 8px 16px 6px 18px;box-shadow:3px 3px 0 var(--color-text)}
.kk-root .kk-btn:active{transform:translate(3px,3px);box-shadow:none}
.kk-root .kk-btn:disabled,.kk-root .kk-btn[aria-disabled="true"]{opacity:0.6;cursor:not-allowed}
.kk-root .kk-btn-primary{background:var(--color-text);color:var(--color-bg)}
.kk-root .kk-btn-danger{border-color:var(--color-red);color:var(--color-red-text);box-shadow:3px 3px 0 var(--color-red)}
.kk-root .kk-btn-quiet{background:transparent;color:var(--color-blue);border-color:transparent;box-shadow:none;text-decoration:underline;text-underline-offset:3px}
.kk-root .kk-chip{--kk-on-amber:var(--color-text);display:inline-flex;align-items:center;gap:var(--space-2);min-height:36px;padding:var(--space-1) var(--space-3);font:inherit;cursor:pointer;background:var(--color-surface);color:var(--color-text);border:2px solid var(--color-blue);border-radius:14px 4px 12px 6px / 6px 12px 4px 14px}
[data-theme="dark"] .kk-chip{--kk-on-amber:var(--color-bg)}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]) .kk-chip{--kk-on-amber:var(--color-bg)}}
[data-theme="light"] .kk-chip{--kk-on-amber:var(--color-text)}
.kk-root .kk-chip[aria-pressed="false"]{border-style:dashed;background:var(--color-amber-soft);color:var(--color-text)}
.kk-root .kk-chip:hover,.kk-root .kk-chip[aria-pressed="true"]{background:var(--color-amber);color:var(--kk-on-amber)}
.kk-chip[aria-pressed="true"] .kk-mark-sealed,.kk-chip[aria-pressed="true"] .kk-mark-waiting,.kk-chip[aria-pressed="true"] .kk-mark-tampered{color:var(--color-text)}
[data-theme="dark"] .kk-chip[aria-pressed="true"] .kk-mark-sealed,[data-theme="dark"] .kk-chip[aria-pressed="true"] .kk-mark-waiting,[data-theme="dark"] .kk-chip[aria-pressed="true"] .kk-mark-tampered{color:var(--color-bg)}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]) .kk-chip[aria-pressed="true"] .kk-mark-sealed,:root:not([data-theme="light"]) .kk-chip[aria-pressed="true"] .kk-mark-waiting,:root:not([data-theme="light"]) .kk-chip[aria-pressed="true"] .kk-mark-tampered{color:var(--color-bg)}}
.kk-theme-button{display:inline-flex;align-items:center;justify-content:center;width:40px;height:40px;padding:0;border:2px solid var(--color-text);border-radius:6px 12px 8px 10px / 10px 6px 12px 8px;background:var(--color-surface);color:var(--color-text);cursor:pointer}
.kk-theme-button{--kk-on-amber:var(--color-text)}
[data-theme="dark"] .kk-theme-button{--kk-on-amber:var(--color-bg)}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]) .kk-theme-button{--kk-on-amber:var(--color-bg)}}
.kk-theme-button:hover{background:var(--color-amber);color:var(--kk-on-amber)}
.kk-plate{position:relative;margin:var(--space-4) 0;padding:10px;background:var(--color-surface);border:2px solid var(--color-border);border-radius:6px 14px 8px 12px / 12px 6px 14px 8px;box-shadow:4px 5px 0 color-mix(in srgb,var(--color-text) 18%,transparent);transform:rotate(-1deg)}
.kk-plate-right{transform:rotate(1deg)}
.kk-plate::before,.kk-plate::after{content:"";position:absolute;top:-10px;width:54px;height:18px;background:var(--color-tape)}
.kk-plate::before{left:-12px;transform:rotate(-35deg)}
.kk-plate::after{right:-12px;transform:rotate(35deg)}
@media (max-width:640px){.kk-plate{max-width: calc(100% - 8px);transform:rotate(-0.5deg)}
.kk-plate-right{transform:rotate(0.5deg)}
.kk-plate::before{left:-4px}
.kk-plate::after{right:-4px}}
.kk-plate img{display:block;max-width:100%;height:auto}
.kk-plate figcaption{margin-top:var(--space-2);font-family:var(--font-heading,"Comic Sans MS",cursive);font-size:1.1rem;text-align:center}
.kk-step{display:inline-flex;align-items:center;justify-content:center;flex:none;width:38px;height:38px;border:2px solid var(--color-border);border-radius:52% 48% 55% 45% / 47% 56% 44% 53%;background:var(--color-surface);font-family:var(--font-heading,"Comic Sans MS",cursive);font-size:1.3rem;line-height:1}
`;
