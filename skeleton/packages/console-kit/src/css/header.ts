/** Header, nav, menu and skip link (D7.1 to D7.5, D15.3). Variables only; motion lives in css/motion.ts. */
export const headerCss = `
.kk-header{position:sticky;top:0;z-index:10;display:flex;align-items:center;flex-wrap:wrap;gap:var(--space-2) var(--space-4);min-height:56px;padding:var(--space-1) var(--space-4);background:var(--color-bg);border-bottom:1.5px solid var(--color-border)}
.kk-header-brand{display:flex;align-items:center;gap:var(--space-2);margin-right:auto}
.kk-header-logo{display:inline-flex;align-items:center}
.kk-header-logo img{height:40px;width:auto}
.kk-mark-dark{display:none}
[data-theme="dark"] .kk-mark-ink{display:none}
[data-theme="dark"] .kk-mark-dark{display:inline}
[data-theme="light"] .kk-mark-dark{display:none}
@media (prefers-color-scheme: dark){:root:not([data-theme="light"]):not([data-theme="dark"]) .kk-mark-ink{display:none}:root:not([data-theme="light"]):not([data-theme="dark"]) .kk-mark-dark{display:inline}}
.kk-root .kk-header-home{display:flex;align-items:center;gap:var(--space-2);color:inherit;text-decoration:none}
.kk-root .kk-header-app{color:inherit;text-decoration:none}
.kk-header-name{font-family:var(--font-heading,"Comic Sans MS",cursive);font-size:1.8rem;line-height:1}
.kk-header-app{font-size:0.95rem;opacity:0.8}
.kk-nav{display:flex;gap:var(--space-4)}
.kk-root .kk-nav-link{color:var(--color-text);text-decoration:none;position:relative}
.kk-root .kk-nav-link:hover{text-decoration:none}
.kk-root .kk-nav-link.kk-current{text-decoration:underline;text-decoration-style:wavy;text-decoration-color:var(--color-red);text-underline-offset:5px}
.kk-menu{display:none;position:relative}
.kk-menu-button{cursor:pointer;min-height:44px;display:inline-flex;align-items:center;padding:0 var(--space-3);border:2px solid var(--color-border);border-radius:14px 4px 12px 6px / 6px 12px 4px 14px;list-style:none}
.kk-menu-list{position:absolute;right:0;top:100%;display:flex;flex-direction:column;gap:var(--space-2);min-width:180px;padding:var(--space-3);background:var(--color-surface);border:2px solid var(--color-border)}
.kk-header-decor:empty{display:none}
@media (max-width: 639px){.kk-nav{display:none}.kk-header-theme{display:none}.kk-menu{display:block}}
`;
