/** Footer (N11). Variables only. */
export const footerCss = `
.kk-footer{position:relative;--kk-pk-scale:0.5;margin-top:calc(var(--space-5) + 192px * var(--kk-pk-scale));padding:var(--space-4);border-top:1.5px solid var(--color-border)}
.kk-footer-inner{max-width:68rem;margin-inline:auto}
.kk-footer-nav{display:flex;flex-wrap:wrap;justify-content:flex-start;gap:var(--space-2) var(--space-4)}
.kk-root .kk-footer-link{display:inline-flex;align-items:center;min-height:44px;color:var(--color-text);text-decoration:none;position:relative}
.kk-built-with{display:grid;justify-items:start;gap:var(--space-2);margin-bottom:var(--space-3)}
.kk-footer-pumpkins{position:absolute;bottom:calc(100% + 1.5px);right:calc(var(--space-4) + max(0px, (100% - 2 * var(--space-4) - 68rem) / 2));display:flex;align-items:flex-end;gap:calc(14px * var(--kk-pk-scale));pointer-events:none}
.kk-pumpkin{position:relative;display:block}
.kk-pumpkin img{display:block;width:100%;height:auto}
.kk-pumpkin .kk-pk-hole,.kk-pumpkin .kk-pumpkin-face{position:absolute;left:0;top:0}
@media (max-width: 640px){.kk-footer{--kk-pk-scale:0.3333}}
.kk-built-with-title{margin:0;font-size:1rem;font-weight:600}
.kk-brand-list{display:flex;flex-direction:column;align-items:flex-start;gap:var(--space-2);margin:0;padding:0;list-style:none}
.kk-brand-row{display:flex;flex-wrap:wrap;justify-content:flex-start;gap:var(--space-2);margin:0;padding:0;list-style:none}
.kk-root .kk-brand-chip{display:inline-flex;align-items:center;gap:8px;min-height:40px;padding:0 14px;border:2px solid var(--color-text);border-radius:6px 12px 8px 10px / 10px 6px 12px 8px;background:var(--color-surface);color:var(--color-text);font-weight:600;font-size:0.95rem;text-decoration:none}
[data-theme="dark"] .kk-mark-lift{fill:currentColor}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]) .kk-mark-lift{fill:currentColor}}
.kk-root .kk-brand-chip:hover,.kk-root .kk-brand-chip:focus-visible{background:var(--color-amber);color:var(--kk-on-amber,var(--color-text))}
`;
