/** Page layouts: hero, stats, note (D8.2, D8.3, D8.9). Variables only; motion lives in css/motion.ts. */
export const layoutCss = `
.kk-page{overflow-x: clip}
.kk-hero{display:grid;grid-template-columns:minmax(0,1fr);gap:var(--space-4);align-items:center;padding:var(--space-4) 0}
.kk-hero-text,.kk-hero-art{min-width:0}
@media (min-width:900px){.kk-hero{grid-template-columns:minmax(0,1.1fr) minmax(0,1fr);gap:var(--space-5);padding:calc(var(--space-5) + var(--space-5)) 0 var(--space-4)}}
.kk-hero-decor:empty{display:none}
.kk-note{color:var(--color-blue);font-style:italic}
.kk-stats{display:flex;flex-wrap:wrap;gap:var(--space-3) var(--space-5);margin:var(--space-4) 0 0;padding:0}
.kk-stat{display:flex;flex-direction:column;min-width:0}
.kk-stat-value{margin:0;font-size:1.6rem;font-weight:700}
.kk-stat-label{font-size:0.9rem;color:var(--color-muted-text)}
.kk-home{max-width:1080px;margin-inline:auto;width:100%;min-width:0}
.kk-section{display:grid;grid-template-columns:minmax(0,1fr);gap:var(--space-4);padding:var(--space-5) 0;min-width:0}
@media (min-width:900px){.kk-split{grid-template-columns:minmax(0,1fr) minmax(0,1fr);align-items:start}}
.kk-scar{display:flex;flex-direction:column;gap:var(--space-2);margin:var(--space-3) 0}
.kk-wrap{min-width:0;overflow-wrap:anywhere}
.kk-inv-list{list-style:none;margin:0;padding:0;min-width:0;display:flex;flex-direction:column}
.kk-inv-row{min-width:0;overflow-wrap:anywhere;padding:var(--space-2) var(--space-1);border-bottom:1px dashed var(--color-border)}
.kk-inv-row:last-child{border-bottom:0}
.kk-inv-row p{margin:0}
.kk-inv-cols{display:grid;grid-template-columns:minmax(0,1.2fr) minmax(0,1fr) minmax(0,2fr) minmax(0,1.2fr) minmax(0,1fr);gap:var(--space-2) var(--space-3);align-items:baseline;min-width:0}
.kk-right{text-align:right}
@media (max-width:640px){.kk-inv-cols{grid-template-columns:repeat(2,minmax(0,1fr))}}
.kk-struck{color:var(--color-muted-text);text-decoration:line-through;text-decoration-color:var(--color-red);text-decoration-thickness:3px}
.kk-inv-total{margin-top:var(--space-4);min-width:0;overflow-wrap:anywhere}
.kk-cards{display:grid;grid-template-columns:minmax(0,1fr);gap:var(--space-4);min-width:0}
@media (min-width:900px){.kk-cards{grid-template-columns:repeat(2,minmax(0,1fr))}}
.kk-steps{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:var(--space-3);min-width:0}
.kk-steps li{display:flex;gap:var(--space-3);align-items:flex-start;min-width:0}
.kk-steps h3,.kk-steps p{margin:0}
.kk-notfound{display:flex;flex-direction:column;gap:var(--space-4);min-height:60vh;padding:var(--space-4) 0}
.kk-notfound-text{min-width:0}
.kk-notfound-art{margin-top:auto;min-width:0}
.kk-scar-row{display:flex;flex-wrap:wrap;gap:var(--space-2) var(--space-3);align-items:baseline;overflow-wrap:anywhere}
.kk-dba-rows{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:var(--space-3);min-width:0}
.kk-dba-row{min-width:0;overflow-wrap:anywhere}
`;
