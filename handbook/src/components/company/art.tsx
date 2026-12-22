import React, {type ReactNode} from 'react';

/** A palette colour a shirt can have (palette.module.css). */
export type Tone = 'teal' | 'blue' | 'violet' | 'rose' | 'amber' | 'green';

const hairs = ['#2b1d16', '#7a4a24', '#a9602e', '#15181c', '#8c8f94'];
const skins = ['#f0c9a8', '#c98f66', '#8a5a3c'];

/** Puts a drawing somewhere. Each one stands on its own bottom centre. */
export function At({x, y, scale = 1, children}: {x: number; y: number; scale?: number; children: ReactNode}): ReactNode {
  return <g transform={`translate(${x} ${y}) scale(${scale})`}>{children}</g>;
}

/** A person from the waist up. `look` picks the skin and the hair. */
export function Person({shirt, look}: {shirt: Tone; look: number}): ReactNode {
  const hair = hairs[look % hairs.length];
  return (
    <>
      {look % 2 === 1 && <path fill={hair} d="M-23-92c0-34 46-34 46 0v34h-46z" />}
      <path fill={`var(--${shirt})`} d="M-36 0c0-34 6-50 24-54h24c18 4 24 20 24 54z" />
      <path fill="#0002" d="M12-54c18 4 24 20 24 54H16c4-22 4-40-4-54z" />
      <path
        fill={skins[look % skins.length]}
        d="M-8-68H8v16q-8 8-16 0zM-18-88a18 20 0 0 1 36 0 18 20 0 0 1-36 0z"
      />
      <path fill={hair} d="M-20-88c-2-34 42-34 40 0-6-12-14-14-24-14-8 0-12 6-16 14z" />
    </>
  );
}

export function Desk({width}: {width: number}): ReactNode {
  const left = -width / 2;
  return (
    <>
      <path fill="var(--wood)" d={`M${left}-66h${width}v10h${-width}z`} />
      <path
        fill="var(--wood-side)"
        d={`M${left}-56h${width}v5h${-width}zM${left + 10}-51h9v51h-9zM${-left - 19}-51h9v51h-9z`}
      />
    </>
  );
}

/** The back of an open laptop. */
export function Laptop(): ReactNode {
  return (
    <>
      <path fill="var(--metal)" d="M-32-42q0-5 5-5h54q5 0 5 5v38h-64z" />
      <path fill="var(--metal-side)" d="M-38-4h76v4h-76z" />
      <circle fill="var(--paper)" cy="-24" r="4" />
    </>
  );
}

export function Plant(): ReactNode {
  return (
    <>
      <path
        fill="var(--green)"
        d="M0-34c-30-6-34-34-30-50 18 6 28 22 30 50zM0-34c30-10 32-38 28-52-18 8-28 26-28 52zM0-34c-8-24-4-50 2-66 10 18 10 44-2 66z"
      />
      <path fill="var(--rose)" d="M-18-36h36l-5 36h-26z" />
    </>
  );
}

/** The mini-PC, 92 by 40. */
export function Box(): ReactNode {
  return (
    <>
      <path fill="var(--case-side)" d="M-42-40h84l4 7h-92z" />
      <path fill="var(--case)" d="M-46-33h92v33h-92z" />
      <path fill="var(--case-side)" d="M-38-23h26v4h-26zM-38-14h26v4h-26z" />
      <circle fill="var(--led)" cx="33" cy="-17" r="4" />
    </>
  );
}

export function Sheet(): ReactNode {
  return (
    <>
      <path fill="#fff" d="M-15-40h20l10 10V0h-30z" />
      <path fill="#9aa7b3" d="M5-40v10h10zM-9-24H9v3H-9zM-9-16H9v3H-9zM-9-8H3v3H-9z" />
    </>
  );
}
