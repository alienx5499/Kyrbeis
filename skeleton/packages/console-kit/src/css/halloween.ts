/** The Halloween layer from the approved mock (N2). A fixed layer that lets every click through,
 * except on the lantern itself, which can be grabbed. Reduced motion is handled by the final
 * prefers-reduced-motion: reduce block of the stylesheet; the components also stop moving. */
export const halloweenCss = `
.kk-halloween{position: fixed;inset:0;z-index:20;pointer-events: none;overflow:hidden}
.kk-lantern-layer{position:absolute;left:0;top:0;width:100%;height:100vh;overflow:clip;pointer-events:none;z-index:20}
.kk-rope{position:absolute;left:0;top:0;width:100%;height:100%;overflow:visible;pointer-events:none}
.kk-rope use{fill:none;stroke-linecap:round;stroke-linejoin:round}
.kk-rope-shadow{stroke:color-mix(in srgb,var(--color-text) 22%,transparent);stroke-width:4;transform:translate(1.5px,1px)}
.kk-rope-cord{stroke:var(--color-text);stroke-width:3}
.kk-rope-strand{stroke:color-mix(in srgb,var(--color-text) 50%,var(--color-bg));stroke-width:1.6;stroke-linecap:butt;stroke-dasharray:2.5 2.5}
.kk-hang{position:absolute;left:0;top:0;width:64px;transform-origin:50% 0;touch-action:none;cursor:grab;will-change:transform;pointer-events:auto}
.kk-hang[data-held]{cursor:grabbing}
.kk-hang-art{position:relative}
.kk-hang-art img{display:block;width:64px;height:auto}
.kk-hang .kk-pk-hole,.kk-hang .kk-pk-face{position:absolute;left:0;top:0}
.kk-hang-glow{position:absolute;left:50%;top:-42px;width:150px;height:150px;margin-left:-75px;border-radius:50%;background:radial-gradient(circle,color-mix(in srgb,var(--color-amber) 35%,transparent),transparent 65%);pointer-events:none;animation:kk-breathe 2.2s ease-in-out infinite}
@keyframes kk-breathe{0%,100%{opacity:.75;transform:scale(1)}50%{opacity:1;transform:scale(1.08)}}
.kk-bat{position:absolute;left:0;top:0;width:51px;color:var(--color-text);opacity:0;transition:opacity .3s;will-change:transform}
.kk-bat[data-on]{opacity:1}
.kk-bat svg{display:block;width:100%;transform-origin:50% 40%}
.kk-bat[data-mode="fly"] svg{animation:kk-flap .14s ease-in-out infinite alternate}
.kk-bat[data-mode="rest"] svg{transform:scaleY(.55) scaleX(.7)}
@keyframes kk-flap{from{transform:scaleY(1)}to{transform:scaleY(.6)}}
@media (max-width:640px){.kk-hang,.kk-hang-art img{width:46px}.kk-hang-glow{top:-52px}}
`;
