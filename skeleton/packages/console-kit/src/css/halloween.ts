/** The Halloween layer from the approved mock (N2). A fixed layer that lets every click through,
 * except on the lantern itself, which can be grabbed. Reduced motion is handled by the final
 * prefers-reduced-motion: reduce block of the stylesheet; the components also stop moving. */
export const halloweenCss = `
.kk-halloween{position: fixed;inset:0;z-index:20;pointer-events: none;overflow:hidden}
.kk-rope{position:absolute;left:0;top:0;width:100%;height:100%;overflow:visible;pointer-events:none}
.kk-rope path{fill:none;stroke:var(--color-text);stroke-width:2;stroke-linecap:round;stroke-linejoin:round}
.kk-hang{position:absolute;left:0;top:0;width:64px;transform-origin:50% 0;touch-action:none;cursor:grab;will-change:transform;pointer-events:auto}
.kk-hang[data-held]{cursor:grabbing}
.kk-hang svg{display:block;width:64px}
.kk-hang .kk-pk-face{animation:kk-flicker 2.2s infinite steps(1)}
.kk-hang-glow{position:absolute;left:50%;top:-42px;width:150px;height:150px;margin-left:-75px;border-radius:50%;background:radial-gradient(circle,color-mix(in srgb,var(--color-amber) 35%,transparent),transparent 65%);pointer-events:none;animation:kk-breathe 2.2s ease-in-out infinite}
@keyframes kk-flicker{0%,100%{fill:var(--kk-pk-flame)}12%{fill:var(--kk-pk-flame-2)}14%{fill:var(--kk-pk-flame-3)}40%{fill:var(--kk-pk-flame-4)}62%{fill:var(--kk-pk-flame-3)}64%{fill:var(--kk-pk-flame-5)}}
@keyframes kk-breathe{0%,100%{opacity:.75;transform:scale(1)}50%{opacity:1;transform:scale(1.08)}}
.kk-bat{position:absolute;left:0;top:0;width:51px;color:var(--color-text);opacity:0;transition:opacity .3s;will-change:transform}
.kk-bat[data-on]{opacity:1}
.kk-bat svg{display:block;width:100%;transform-origin:50% 40%}
.kk-bat[data-mode="fly"] svg{animation:kk-flap .14s ease-in-out infinite alternate}
.kk-bat[data-mode="rest"] svg{transform:scaleY(.55) scaleX(.7)}
@keyframes kk-flap{from{transform:scaleY(1)}to{transform:scaleY(.6)}}
@media (max-width:640px){.kk-hang,.kk-hang svg{width:46px}.kk-hang-glow{top:-52px}}
`;
