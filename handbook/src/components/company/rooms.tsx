import React, {type ReactNode} from 'react';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {At, Box, Desk, Laptop, Person, Plant, type Tone} from './art';
import {shotsIn} from './shots';

/** A screenshot on the wall, 2560 by 1800 like all of the handbook's. */
function Wall({src, x, y, width}: {src: string; x: number; y: number; width: number}): ReactNode {
  const height = (width * 1800) / 2560;
  return (
    <>
      <path fill="var(--case)" d={`M${x - 7} ${y - 7}h${width + 14}v${height + 14}h${-width - 14}z`} />
      <image href={src} x={x} y={y} width={width} height={height} />
    </>
  );
}

function Lamp({x}: {x: number}): ReactNode {
  return (
    <>
      <path stroke="var(--case)" strokeWidth="2" d={`M${x} 0v62`} />
      <path fill="var(--slab)" d={`M${x - 26} 78q0-20 26-20t26 20z`} />
      <path fill="var(--bulb)" d={`M${x - 14} 78h28q-4 8-14 8t-14-8z`} />
    </>
  );
}

function Seat({x, shirt, look}: {x: number; shirt: Tone; look: number}): ReactNode {
  return (
    <>
      <At x={x} y={418} scale={1.12}>
        <Person shirt={shirt} look={look} />
      </At>
      <At x={x} y={462}>
        <Desk width={170} />
      </At>
      <At x={x} y={396} scale={0.9}>
        <Laptop />
      </At>
    </>
  );
}

function Cabinet(): ReactNode {
  return (
    <>
      <path fill="var(--slab)" d="M-44-150h88v150h-88z" />
      <path fill="var(--metal-side)" d="M-36-142h72v30h-72zM-36-106h72v30h-72zM-36-70h72v30h-72zM-36-34h72v26h-72z" />
      <path fill="var(--paper)" d="M-10-130h20v5h-20zM-10-94h20v5h-20zM-10-58h20v5h-20zM-10-24h20v5h-20z" />
    </>
  );
}

function Meeting(): ReactNode {
  const people: [Tone, number][] = [['teal', 3], ['amber', 4], ['rose', 0]];
  return (
    <>
      {people.map(([shirt, look], index) => (
        <At key={shirt} x={200 + index * 130} y={420} scale={1.12}>
          <Person shirt={shirt} look={look} />
        </At>
      ))}
      <At x={330} y={462}>
        <Desk width={400} />
      </At>
      <At x={265} y={396} scale={0.9}>
        <Laptop />
      </At>
    </>
  );
}

/** The four storeys above the ground, from the top down, 640 by 480 each. */
export function useStoreys(): {wall: string; room: ReactNode}[] {
  const {i18n} = useDocusaurusContext();
  const shots = shotsIn(i18n.currentLocale);
  return [
    {
      wall: 'var(--teal-wall)',
      room: (
        <>
          <Wall src={shots.photos} x={150} y={104} width={300} />
          <Lamp x={100} />
          <Lamp x={520} />
          <Seat x={196} shirt="rose" look={1} />
          <Seat x={410} shirt="blue" look={0} />
          <At x={570} y={462} scale={1.3}>
            <Plant />
          </At>
        </>
      ),
    },
    {
      wall: 'var(--blue-wall)',
      room: (
        <>
          <Wall src={shots.pull} x={210} y={100} width={310} />
          <Lamp x={130} />
          <Lamp x={570} />
          <Seat x={150} shirt="violet" look={3} />
          <Seat x={340} shirt="green" look={2} />
          <Seat x={530} shirt="amber" look={1} />
        </>
      ),
    },
    {
      wall: 'var(--violet-wall)',
      room: (
        <>
          <Wall src={shots.call} x={190} y={92} width={330} />
          <Lamp x={110} />
          <Lamp x={590} />
          <Meeting />
        </>
      ),
    },
    {
      wall: 'var(--amber-wall)',
      room: (
        <>
          <Wall src={shots.files} x={170} y={104} width={300} />
          <Lamp x={110} />
          <Lamp x={540} />
          <Seat x={200} shirt="green" look={1} />
          <At x={350} y={462}>
            <Cabinet />
          </At>
          <Seat x={500} shirt="blue" look={2} />
        </>
      ),
    },
  ];
}

/** The cellar, with the box on its shelf. */
export function Cellar(): ReactNode {
  return (
    <>
      <path fill="var(--cellar)" d="M0 0h640v480H0z" />
      <path fill="var(--earth)" d="M0 18h640v444H0z" />
      <path
        fill="#0003"
        d="M0 120h640v3H0zM0 220h640v3H0zM0 320h640v3H0zM160 18h3v102h-3zM400 18h3v102h-3zM90 120h3v100h-3zM300 120h3v100h-3zM520 120h3v100h-3zM160 220h3v100h-3zM420 220h3v100h-3z"
      />
      <path fill="var(--wood-side)" d="M190 300h270v12H190zM206 312h10v150h-10zM434 312h10v150h-10zM190 400h270v10H190z" />
      <At x={325} y={300} scale={1.5}>
        <Box />
      </At>
      <path fill="var(--wood)" d="M232 354h72v46h-72z" />
      <path fill="var(--wood-side)" d="M262 354h12v46h-12z" />
      <path fill="var(--rose)" d="M352 366h60v34h-60z" />
      <path fill="var(--paper)" d="M364 376h36v10h-36z" />
      <path fill="var(--metal-side)" d="M537 252h6v170h-6z" />
      <path fill="var(--wood)" d="M516 418h48l6 44h-60z" />
    </>
  );
}
