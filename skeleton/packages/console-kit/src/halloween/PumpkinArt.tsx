/** The hand-drawn jack-o'-lantern from the approved mock. Decorative: callers hide it from assistive tech. */
const INK = "var(--kk-pk-outline)";

export function PumpkinArt() {
  return (
    <>
      <path
        d="M60 14c-4-8-2-12 3-13"
        fill="none"
        stroke={INK}
        strokeWidth="3"
        strokeLinecap="round"
      />
      <path
        d="M64 10c6-6 14-5 17 1-6 1-11 1-17-1z"
        fill="var(--kk-pk-leaf)"
        stroke={INK}
        strokeWidth="2.2"
        strokeLinejoin="round"
      />
      <g>
        <path
          d="M60 18c-30-4-52 14-52 44s22 46 52 44c30 2 52-14 52-44S90 14 60 18z"
          fill="var(--kk-pk-body)"
          stroke={INK}
          strokeWidth="3"
          strokeLinejoin="round"
        />
        <path
          d="M60 19c-14 6-18 28-17 44s5 37 17 42M60 19c14 6 18 28 17 44s-5 37-17 42M30 26c-10 10-12 28-10 40s8 28 18 34M90 26c10 10 12 28 10 40s-8 28-18 34"
          fill="none"
          stroke={INK}
          strokeWidth="2"
          opacity=".55"
          strokeLinecap="round"
        />
        <g
          className="kk-pk-face"
          fill="var(--kk-pk-flame)"
          stroke={INK}
          strokeWidth="2.2"
          strokeLinejoin="round"
        >
          <path d="M33 50l12-11 9 14z" />
          <path d="M87 50L75 39l-9 14z" />
          <path d="M56 60l4-8 4 8z" />
          <path d="M28 70c10 14 54 16 64 0-5 2-9 3-12 3l-3 6-5-5c-3 1-8 1-12 0l-5 5-4-6c-5 0-9-1-13-3z" />
        </g>
      </g>
    </>
  );
}
