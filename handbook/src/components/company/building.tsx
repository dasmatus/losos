import React, {type ReactNode} from 'react';
import {Cellar, useStoreys} from './rooms';
import styles from './tower.module.css';

/** The building's plan, in the drawing's own units. */
export enum Plan {
  Wide = 640,
  Floor = 480,
  /** The street, below the four storeys. */
  Street = 1920,
}

/** A row of houses along the street, no two alike. */
function houses(seed: number): string {
  let path = '';
  let x = -1500;
  for (let index = seed; x < 2600; index++) {
    const wide = 90 + ((index * 53) % 90);
    path += `M${x} ${Plan.Street}v${-70 - ((index * 97) % 170)}h${wide}V${Plan.Street}z`;
    x += wide + ((index * 31) % 40);
  }
  return path;
}

const near = houses(8);
const far = houses(3);

/** The building cut open, from the roof to the box in the cellar. Under
 * reduced motion, and without scripts, the whole of it stands beside its
 * words; otherwise tower-ride.ts moves the view down it. */
export function Building(): ReactNode {
  const storeys = useStoreys();
  const riser = `M54 60V${Plan.Street + 285}H250`;
  return (
    <svg className={styles.view} data-part="view" viewBox="-40 -170 720 2620" aria-hidden="true">
      <path fill="var(--town)" d={far} />
      <path fill="var(--town-near)" d={near} />
      <path fill="var(--street)" d={`M-3000 ${Plan.Street - 30}h7000v30h-7000z`} />
      <path fill="var(--cellar)" d={`M-3000 ${Plan.Street}h7000v3000h-7000z`} />
      <path
        fill="var(--earth)"
        d="M-3000 2090q700-50 1500 0t1500 0 1500 0 2500-20v24q-1000 40-2500 20t-1500 0-1500 0-1500 0z"
      />
      <path fill="var(--case)" d="M-22-26h684v2448h-684z" />
      <path fill="var(--slab)" d="M420-90h120v64H420zM60-60h70v34H60z" />
      <path fill="none" stroke="var(--case)" strokeWidth="3" d="M95-60v-90M75-140h40M80-124h30" />
      {storeys.map(({wall, room}, index) => (
        <g key={wall} transform={`translate(0 ${index * Plan.Floor})`}>
          <path fill={wall} d="M0 0h640v462H0z" />
          <path fill="var(--slab)" d="M0 462h640v18H0z" />
          {room}
        </g>
      ))}
      <g transform={`translate(0 ${Plan.Street})`}>
        <Cellar />
      </g>
      <g fill="none" strokeWidth="8">
        <path stroke="var(--cable)" d={`${riser}M54 440h50M54 920h50M54 1400h50M54 1880h50`} />
        <path data-part="live" stroke="var(--live)" pathLength="1" strokeDasharray="1 1" d={riser} />
      </g>
      {storeys.map(({wall}, index) => (
        <circle key={wall} data-part="pulse" fill="var(--led)" r="9" cx="54" cy={200 + index * Plan.Floor} />
      ))}
    </svg>
  );
}
