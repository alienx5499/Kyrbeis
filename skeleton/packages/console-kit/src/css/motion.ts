/** The only motion in the Kit (D5): button wobble and press, chip and link hover,
 * and the proof path drawing itself once. No motion on scroll. The reduced-motion
 * block is the last rule of the whole stylesheet. */
export const motionCss = `
@keyframes kk-wobble{0%{transform:rotate(0)}30%{transform:rotate(-1.8deg)}70%{transform:rotate(1.8deg)}100%{transform:rotate(0)}}
@keyframes kk-draw{from{stroke-dashoffset:1}to{stroke-dashoffset:0}}
.kk-root .kk-btn{transition:transform 0.1s ease,box-shadow 0.1s ease}
.kk-root .kk-btn:hover:not(:disabled):not([aria-disabled="true"]){animation:kk-wobble 0.35s ease-in-out}
.kk-root .kk-btn:active{animation:none}
.kk-root .kk-chip{transition:background-color 0.15s ease,color 0.15s ease}
.kk-root a{transition:color 0.15s ease}
.kk-proof-draw path{stroke-dasharray:1;stroke-dashoffset:0;animation:kk-draw 0.6s ease-out 1 both}
@media (prefers-reduced-motion: reduce){*,*::before,*::after{animation:none !important;transition:none !important}}
`;
