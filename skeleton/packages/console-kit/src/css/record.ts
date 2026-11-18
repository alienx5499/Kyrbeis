/** Home record section: session chips and the action list (D8.4 to D8.6). Variables only. */
export const recordCss = `
.kk-chips{display:flex;flex-direction:column;gap:var(--space-3);min-width:0}
.kk-chip-row{display:flex;flex-wrap:wrap;gap:var(--space-2);align-items:center}
.kk-actions{list-style:none;margin:0 0 var(--space-3);padding:0;min-width:0}
.kk-action-row{border-bottom:1px dashed var(--color-border)}
.kk-action-row:last-child{border-bottom:0}
.kk-action-btn{display:grid;grid-template-columns:2.5rem minmax(0,1fr) auto;grid-template-areas:"seq tool time" ". path path";gap:0 var(--space-3);width:100%;min-height:44px;padding:var(--space-2);font:inherit;text-align:left;color:var(--color-text);background:transparent;border:0;cursor:pointer;overflow-wrap:break-word;word-break:normal}
.kk-root .kk-action-btn{border:0;background:transparent;border-radius:0}
.kk-root .kk-action-btn:hover{background:var(--color-amber-soft)}
@media (max-width:480px){.kk-action-btn{grid-template-areas:"seq tool" ". time" ". path"}}
.kk-action-btn .kk-seq{grid-area:seq;color:var(--color-muted-text)}
.kk-action-btn strong{grid-area:tool}
.kk-action-btn time{grid-area:time;font-size:0.85rem}
.kk-action-path{grid-area:path;font-size:0.85rem;min-width:0}
.kk-tone-soft{color:var(--color-muted-text)}
.kk-tone-blue{color:var(--color-blue)}
.kk-action-selected{background:var(--color-amber-soft)}
.kk-action-tools{display:flex;flex-wrap:wrap;gap:var(--space-3);align-items:center;margin-top:var(--space-3)}
`;
