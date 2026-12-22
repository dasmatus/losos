import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import {mix, smooth, span} from '../../lander/math';
import {At, Box} from '../art';
import {Ask, Ground} from '../ask';
import {fade, part, parts, put, type Draw} from '../scene';
import styles from '../ask.module.css';

const blocks = Array.from({length: 9}, (_, index) => index);

/** A block's place in the bucket. */
const shelf = (index: number): [number, number] => [462 + (index % 3) * 44, 372 - Math.floor(index / 3) * 44];

/** The box fills the bucket and dies, and a new one is filled from it.
 * Reduced motion shows the moment between: a new box, a full bucket. */
function play(root: HTMLElement): Draw {
  const [old, cross, fresh] = ['old', 'cross', 'new'].map((name) => part(root, name));
  const copies = parts(root, 'block');
  return (at) => {
    const dead = span(at, 0.42, 0.5);
    fade(old, 1 - dead * 0.7);
    fade(cross, dead);
    fade(fresh, smooth(span(at, 0.52, 0.6)));
    copies.forEach((copy, index) => {
      const go = smooth(span(at, 0.06 + index * 0.022, 0.2 + index * 0.022));
      const back = smooth(span(at, 0.63 + index * 0.02, 0.77 + index * 0.02));
      const [x, y] = shelf(index);
      const lift = Math.sin(go * Math.PI) * 90 * (1 - back) + Math.sin(back * Math.PI) * 40;
      put(copy, mix(mix(190, x, go), 250, back), mix(mix(185, y, go), 465, back) - lift);
      fade(copy, Math.min(1, go * 6, 1 - span(back, 0.85, 1)));
    });
  };
}

export function BackupAsk(): ReactNode {
  return (
    <Ask
      ground={Ground.Violet}
      law={<Translate id="losos.companies.ask.backup.law">NIS2 Art. 21(2)(c)</Translate>}
      still={0.61}
      play={play}
      title={<Translate id="losos.companies.ask.backup.title">What happens when the machine dies?</Translate>}
      answer={
        <Translate id="losos.companies.ask.backup.answer">
          The box encrypts its backups and sends them to a bucket you choose.
          Your recovery code brings everything back, on the same box or on a
          new one.
        </Translate>
      }>
      <g data-part="old" opacity="0.3">
        <At x={150} y={220} scale={2.3}>
          <Box />
        </At>
      </g>
      <path data-part="cross" className={styles.cross} d="M100 130l100 100M200 130l-100 100" />
      <path fill="var(--locker)" d="M420 150h170l-18 260H438z" />
      <path fill="var(--locker-side)" d="M410 130h190v34H410z" />
      <text x="505" y="448" textAnchor="middle">
        <Translate id="losos.companies.ask.backup.bucket">A bucket you pick</Translate>
      </text>
      <g data-part="new">
        <At x={150} y={500} scale={2.3}>
          <Box />
        </At>
        <text x="44" y="542">
          <Translate id="losos.companies.ask.backup.new">New box, same recovery code</Translate>
        </text>
      </g>
      {blocks.map((index) => {
        const [x, y] = shelf(index);
        return (
          <g key={index} data-part="block" transform={`translate(${x} ${y})`}>
            <path fill="var(--violet)" d="M-17-17h34v34h-34z" />
            <path fill="var(--violet-wall)" d="M-6-2v-4a6 6 0 0 1 12 0v4h2V9H-8V-2zm3 0h6v-4a3 3 0 0 0-6 0z" />
          </g>
        );
      })}
    </Ask>
  );
}
