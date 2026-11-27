import { swarmCss } from "./swarm.js";

/** The only motion in the Kit (D5): button wobble and press, chip and link hover,
 * and the proof path drawing itself once. No motion on scroll. The reduced-motion
 * block is the last rule of the whole stylesheet. */
export const motionCss = `
@keyframes kk-wobble{0%{transform:rotate(0)}30%{transform:rotate(-1.8deg)}70%{transform:rotate(1.8deg)}100%{transform:rotate(0)}}
@keyframes kk-draw{from{transform:scaleY(0)}to{transform:scaleY(1)}}
.kk-root .kk-btn{transition:transform 0.1s ease,box-shadow 0.1s ease}
.kk-root .kk-btn:hover:not(:disabled):not([aria-disabled="true"]){animation:kk-wobble 0.35s ease-in-out}
.kk-root .kk-btn:active{animation:none}
.kk-root .kk-chip{transition:background-color 0.15s ease,color 0.15s ease}
.kk-root a{transition:color 0.15s ease}
.kk-proof-step:not(.kk-proof-root)::after{animation:kk-draw 0.6s ease-out 1 both}
.kk-root a:not([class])::after,.kk-root .kk-nav .kk-nav-link::after,.kk-root .kk-footer-link::after{clip-path:inset(0 100% 0 0);transition:clip-path .45s cubic-bezier(.65,0,.35,1)}
.kk-root a:not([class]):hover::after,.kk-root a:not([class]):focus-visible::after,.kk-root .kk-nav .kk-nav-link:hover::after,.kk-root .kk-nav .kk-nav-link:focus-visible::after,.kk-root .kk-footer-link:hover::after,.kk-root .kk-footer-link:focus-visible::after{clip-path:inset(0 0 0 0)}
.kk-root .kk-brand-chip{transition:background-color .15s ease}
.kk-root .kk-brand-chip:hover{animation:kk-wobble .35s ease-in-out}
.kk-root a:not([class]){transition:text-decoration-color .2s ease}
.kk-root a:not([class]):hover,.kk-root a:not([class]):focus-visible{text-decoration-color:transparent}
.kk-state-delayed{animation:kk-state-in .2s ease 400ms both}
@keyframes kk-state-in{from{opacity:0;visibility:hidden}to{opacity:1;visibility:visible}}
@property --kk-r{syntax:"<length>";inherits:false;initial-value:0px}
::view-transition-old(root){animation:none;z-index:-1}
::view-transition-new(root){mix-blend-mode:normal;mask-image:radial-gradient(circle at var(--kk-at,0 100%),black var(--kk-r),transparent calc(var(--kk-r) + 2px));animation:kk-reveal .78s cubic-bezier(.55,0,1,.45) .05s both}
::view-transition-group(kk-bats),::view-transition-old(kk-bats),::view-transition-new(kk-bats){animation:none}
@keyframes kk-reveal{from{--kk-r:0px}to{--kk-r:150vmax}}
${swarmCss}
@media (prefers-reduced-motion: reduce){*,*::before,*::after{animation:none !important;transition:none !important}.kk-swarm{display:none !important}::view-transition-old(root),::view-transition-new(root){animation:none !important;mask:none}}
`;
