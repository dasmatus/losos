import React, {type ReactNode} from 'react';
import {At, Box, Desk, Person, Plant, Sheet, type Tone} from './art';
import styles from './offices.module.css';

/** Where the two offices differ: one keeps its files in a cloud above the
 * room, the other in a box below it. */
export enum Office {
  Rented = 'rented',
  Owned = 'owned',
}

/** How far the owned office is raised, to leave room for its cellar. */
export enum Lift {
  Rented = 0,
  Owned = -150,
}

function Screen(): ReactNode {
  return (
    <>
      <path fill="var(--screen)" d="M-44-66h88v58h-88zM-6-8H6v6H-6zM-22-3h44v3h-44z" />
      <path data-part="screen" fill="var(--accent)" d="M-38-60h76v46h-76z" />
      <path data-part="work" fill="#fff" d="M-30-52h34v4h-34zM-30-42h54v4h-54zM-30-32h46v4h-46zM-30-22h26v4h-26z" />
      <path
        data-part="lost"
        opacity="0"
        fill="none"
        stroke="#d1756c"
        strokeWidth="5"
        strokeLinecap="round"
        d="M-12-49L12-25M12-49l-24 24"
      />
    </>
  );
}

function Seat({x, shirt, look}: {x: number; shirt: Tone; look: number}): ReactNode {
  return (
    <>
      <At x={x + 42} y={470} scale={1.05}>
        <Person shirt={shirt} look={look} />
      </At>
      <At x={x} y={504}>
        <Desk width={190} />
      </At>
      <At x={x - 34} y={438}>
        <Screen />
      </At>
    </>
  );
}

function Cloud(): ReactNode {
  return (
    <At x={330} y={150} scale={0.8}>
      <path
        fill="var(--cloud-side)"
        d="M-96 6q-46 0-46-40t44-42q8-52 64-52 40 0 58 34 60-10 72 42 44 6 44 34t-40 24z"
      />
      <path fill="var(--cloud)" d="M-96-2q-40 0-40-34t42-38q6-48 58-48 38 0 54 34 58-10 70 40 40 6 40 26t-36 20z" />
    </At>
  );
}

/** What hangs over each head on the day a colleague joins: a price tag in
 * the rented office, a ticked account in the owned one. */
function Badges({office}: {office: Office}): ReactNode {
  const spots = [[208, 332], [442, 332], [576, 302]];
  return spots.map(([x, y]) => (
    <g key={x} data-part="badge" opacity="0">
      <At x={x} y={y} scale={0.9}>
        {office === Office.Owned ? (
          <>
            <path fill="var(--accent)" d="M-13-13h26v26h-26z" />
            <path fill="none" stroke="#fff" strokeWidth="4" d="M-6 0l4 5 8-10" />
          </>
        ) : (
          <>
            <path fill="var(--crit)" d="M-26-14h52v28h-52z" />
            <path fill="#fff" d="M-16-4h32v3h-32zM-16 4h20v3h-20z" />
          </>
        )}
      </At>
    </g>
  ));
}

function Around({office}: {office: Office}): ReactNode {
  if (office === Office.Rented) {
    return (
      <>
        <path fill="var(--rented-floor)" d="M-900 504h2440v400H-900z" />
        <path fill="var(--slab)" d="M18 228h604v12H18z" />
        <path fill="var(--rented-wall)" d="M30 240h580v264H30z" />
        <path className={styles.wire} d="M330 154v68H128v214M330 222h70v214" />
        <path data-part="cut" className={styles.cut} opacity="0" d="M314 172l32 32M346 172l-32 32" />
        <Cloud />
      </>
    );
  }
  return (
    <>
      <path fill="var(--cellar)" d="M-900 354h2440v600H-900z" />
      <path fill="var(--earth)" d="M30 372h580v170H30z" />
      <path fill="var(--slab)" d="M18 78h604v12H18zM18 354h604v18H18z" />
      <path fill="var(--owned-wall)" d="M30 90h580v264H30z" />
      <path className={styles.wire} d="M480 470v-62H128V286M400 408V286" />
      <path className={styles.wire} strokeDasharray="2 12" d="M530 490h400" />
      <path data-part="cut" className={styles.cut} opacity="0" d="M562 474l32 32M594 474l-32 32" />
      <path fill="var(--wood-side)" d="M390 510h180v10H390z" />
      <At x={480} y={510} scale={1.35}>
        <Box />
      </At>
    </>
  );
}

/** One of the two offices, at nine in the morning. office-day.ts takes it
 * through the rest of the day. */
export function Room({office}: {office: Office}): ReactNode {
  return (
    <svg className={styles.room} data-part={office} viewBox="0 -30 640 580" preserveAspectRatio="xMidYMax meet">
      <Around office={office} />
      <g transform={`translate(0 ${office === Office.Owned ? Lift.Owned : Lift.Rented})`}>
        <At x={30} y={504} scale={0.9}>
          <Plant />
        </At>
        <Seat x={166} shirt="rose" look={1} />
        <Seat x={400} shirt="blue" look={0} />
        <g data-part="colleague" opacity="0">
          <At x={576} y={504}>
            <path fill="var(--screen)" d="M-30-70h60l-4 70H6L0-40-6 0h-20z" />
          </At>
          <At x={576} y={440} scale={1.05}>
            <Person shirt="amber" look={2} />
          </At>
        </g>
        <Badges office={office} />
      </g>
      {[0, 1, 2, 3].map((index) => (
        <g key={index} data-part="sheet" opacity="0">
          <Sheet />
        </g>
      ))}
      <g data-part="order" opacity="0">
        <path fill="#fff" d="M-34-44h68V0h-68z" />
        <path fill="none" stroke="#18212a" strokeWidth="3" d="M-34-44L0-18l34-26M-34-44h68V0h-68z" />
        <circle fill="#a8443c" cy="-14" r="8" />
      </g>
    </svg>
  );
}
