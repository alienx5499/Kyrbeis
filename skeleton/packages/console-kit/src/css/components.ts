/** Rules for the existing Kit components; later tasks restyle them. Variables only. */
export const componentsCss = `
.card{background:var(--color-surface);border:1px solid var(--color-border);border-radius:var(--radius-md);padding:var(--space-4);margin-bottom:var(--space-3)}
.muted{color:var(--color-muted-text)}
.kk-root button{font:inherit;color:inherit;background:var(--color-surface);border:1px solid var(--color-border);border-radius:var(--radius-sm);padding:var(--space-2) var(--space-3);cursor:pointer;min-height:2.75rem;text-align:left}
.kk-root button:hover{border-color:var(--color-muted-text)}
.row{display:flex;flex-wrap:wrap;gap:var(--space-2);align-items:center}
.rows>li+li{margin-top:var(--space-2)}
.rows button{width:100%;border-color:transparent}
.current,.superseded{border-radius:var(--radius-md);overflow-wrap:anywhere}
.current{opacity:1;border:1px solid var(--color-border)}
.superseded{opacity:0.6;border:1px dashed var(--color-superseded-border)}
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
.kk-hex{cursor:help;border-bottom:1.5px dotted var(--color-muted-text);white-space:nowrap}
.kk-state{color:var(--color-muted-text);font-style:italic}
.kk-card-alarm.kk-state{color:var(--color-text);font-style:normal}
@keyframes kk-spin{to{transform:rotate(360deg)}}
.kk-findings{margin:var(--space-2) 0 0;padding-left:var(--space-4)}
.kk-findings li{margin-bottom:var(--space-2);overflow-wrap:anywhere}
.kk-alarm-title{font-family:var(--font-heading,"Comic Sans MS",cursive);font-size:1.3rem;color:var(--color-red-text)}
.kk-leaves{display:block;margin-top:var(--space-1);font-family:var(--font-mono,ui-monospace,monospace)}
.kk-hash-words{color:var(--color-red-text);font-style:italic}
.kk-rev{padding:var(--space-1)}
.kk-rev-current{border:2px solid var(--color-border);border-radius:14px 4px 12px 6px / 6px 12px 4px 14px;background:var(--color-surface)}
.kk-rev-superseded{border:2px dashed var(--color-superseded-border);border-radius:6px 14px 8px 12px / 12px 6px 14px 8px}
.kk-field{display:inline-flex;flex-direction:column;gap:var(--space-1);font-weight:700}
.kk-root .kk-input,.kk-root .kk-select{font:inherit;font-weight:400;min-height:44px;padding:var(--space-1) var(--space-2);background:var(--color-surface);color:var(--color-text);border:2px solid var(--color-border);border-radius:10px 4px 9px 5px / 5px 9px 4px 10px}
`;
