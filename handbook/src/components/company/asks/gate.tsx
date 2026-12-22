import React, {type ReactNode} from 'react';
import clsx from 'clsx';
import Translate from '@docusaurus/Translate';
import {mix, noise} from '../../lander/math';
import {At, Box, Person} from '../art';
import {Ask, Ground} from '../ask';
import {fade, parts, put, type Draw} from '../scene';
import styles from '../ask.module.css';

const strangers = [0, 1, 2, 3, 4, 5, 6];

/** Calls from the internet fly at the office's network and bounce off. */
function play(root: HTMLElement): Draw {
  const calls = parts(root, 'call');
  return (at) =>
    calls.forEach((call, index) => {
      const angle = -2.9 + index * 0.44 + (index > 3 ? 0.5 : 0);
      const flight = (at * 4 + 0.4 + noise(index, 2)) % 1;
      const back = flight > 0.55;
      const part = back ? (flight - 0.55) / 0.45 : flight / 0.55;
      const far = back ? mix(212, 300, part) : mix(330, 212, part);
      const turn = (angle * 180) / Math.PI;
      put(call, 320 + Math.cos(angle) * far, 290 + Math.sin(angle) * far, `rotate(${turn})`);
      fade(call, back ? 1 - part : Math.min(1, part * 3));
    });
}

export function GateAsk(): ReactNode {
  return (
    <Ask
      ground={Ground.Night}
      law={<Translate id="losos.companies.ask.gate.law">NIS2 Art. 21(2)(i)</Translate>}
      play={play}
      title={<Translate id="losos.companies.ask.gate.title">Who can get to the admin pages?</Translate>}
      answer={
        <Translate id="losos.companies.ask.gate.answer">
          Only people on your own network, even with remote access on. Ten
          failed sign-ins throttle an address, and an audit log records
          setting changes and password resets.
        </Translate>
      }>
      <circle fill="#1f4a55" stroke="var(--live)" strokeWidth="4" cx="320" cy="290" r="196" />
      <At x={320} y={318} scale={1.5}>
        <Box />
      </At>
      <At x={232} y={442} scale={0.8}>
        <Person shirt="green" look={1} />
      </At>
      <At x={410} y={442} scale={0.8}>
        <Person shirt="rose" look={2} />
      </At>
      <path
        className={clsx(styles.line, styles.dots)}
        style={{stroke: 'var(--led)'}}
        d="M242 366l46-40M400 366l-46-40"
      />
      <text x="320" y="160" textAnchor="middle">
        <Translate id="losos.companies.ask.gate.network">Your network</Translate>
      </text>
      {strangers.map((index) => (
        <g key={index} data-part="call" opacity="0">
          <path fill="#d1756c" d="M-13-9h26V9h-26z" />
        </g>
      ))}
    </Ask>
  );
}
