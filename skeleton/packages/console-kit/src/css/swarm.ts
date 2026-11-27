/** The bat swarm layer of the theme switch: transform and opacity only. The pose images stack and
 * take turns being visible (cycle 0,1,2,1); the fly keyframes carry everything through custom
 * properties set per bat. */
export const swarmCss = `
.kk-swarm{position:fixed;inset:0;z-index:2147483000;pointer-events:none;overflow:hidden;color:black;view-transition-name:kk-bats}
[data-theme="dark"] .kk-swarm{filter:invert(.9)}
.kk-bat-fly{position:absolute;left:calc(var(--w) / -2);bottom:calc(var(--w) * -.3);width:var(--w);aspect-ratio:5 / 3;opacity:0;will-change:transform;animation:kk-bat-fly var(--ft) cubic-bezier(.25,.5,.5,1) var(--delay) both}
.kk-swarm[data-corner^="t"] .kk-bat-fly{bottom:auto;top:calc(var(--w) * -.3)}
.kk-swarm[data-corner$="r"] .kk-bat-fly{left:auto;right:calc(var(--w) / -2)}
.kk-bat-weave{position:absolute;inset:0;animation:kk-bat-weave .35s ease-in-out var(--phase) infinite alternate}
.kk-bat-main .kk-bat-weave{filter:drop-shadow(var(--ink) 0 currentColor)}
.kk-bat-pose{position:absolute;inset:0;width:100%;height:100%;object-fit:contain;opacity:0;animation:step-end calc(var(--pose) * 4) var(--phase) infinite}
.kk-bat-pose-0{animation-name:kk-pose-0}
.kk-bat-pose-1{animation-name:kk-pose-1}
.kk-bat-pose-2{animation-name:kk-pose-2}
@keyframes kk-bat-fly{0%{opacity:0;transform:translate(0,0) scale(var(--s0)) rotate(var(--rot))}2%{opacity:var(--op)}100%{opacity:var(--op);transform:translate(var(--tx),var(--ty)) scale(var(--s1)) rotate(var(--rot))}}
@keyframes kk-bat-weave{from{translate:calc(var(--wx) * -1) calc(var(--wy) * -1)}to{translate:var(--wx) var(--wy)}}
@keyframes kk-pose-0{0%{opacity:1}25%,100%{opacity:0}}
@keyframes kk-pose-1{0%{opacity:0}25%{opacity:1}50%{opacity:0}75%,100%{opacity:1}}
@keyframes kk-pose-2{0%,25%{opacity:0}50%{opacity:1}75%,100%{opacity:0}}
`;
