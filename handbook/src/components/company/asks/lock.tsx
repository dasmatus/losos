import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import {span} from '../../lander/math';
import {Ask, Ground} from '../ask';
import {fade, parts, type Draw} from '../scene';
import styles from '../ask.module.css';

const inputs = [250, 190, 280, 220, 170, 240];

/** The inputs of the lock file, ticked off one by one. */
function play(root: HTMLElement): Draw {
  const ticks = parts<SVGPathElement>(root, 'tick');
  return (at) =>
    ticks.forEach((tick, index) => {
      const drawn = span(at, 0.12 + index * 0.11, 0.21 + index * 0.11);
      tick.style.strokeDashoffset = String(1 - drawn);
      fade(tick, drawn > 0 ? 1 : 0);
    });
}

export function LockAsk(): ReactNode {
  return (
    <Ask
      ground={Ground.Amber}
      law={<Translate id="losos.companies.ask.lock.law">NIS2 Art. 21(2)(d)</Translate>}
      play={play}
      title={<Translate id="losos.companies.ask.lock.title">How do you know what software it runs?</Translate>}
      answer={
        <Translate id="losos.companies.ask.lock.answer">
          All of LosOS is public source. Every box builds from pinned inputs
          in one lock file, so you can check each of them.
        </Translate>
      }>
      <path fill="var(--surface)" d="M70 20h500v520H70z" />
      <text x="110" y="76">
        flake.lock
      </text>
      {inputs.map((wide, index) => (
        <g key={wide} transform={`translate(110 ${128 + index * 68})`}>
          <path fill="var(--metal)" d={`M0-10h${wide}v14H0z`} />
          <path fill="var(--accent)" opacity="0.55" d={`M0 14h${330 - index * 9}v8H0z`} />
          <path
            data-part="tick"
            className={styles.tick}
            pathLength="1"
            strokeDasharray="1 1"
            d="M372-4l16 18 32-40"
          />
        </g>
      ))}
    </Ask>
  );
}
