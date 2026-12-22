import React, {type ReactNode} from 'react';
import clsx from 'clsx';
import Translate from '@docusaurus/Translate';
import {span} from '../../lander/math';
import {At, Box, Person, Sheet} from '../art';
import {Ask, Ground} from '../ask';
import {fade, part, parts, put, type Draw} from '../scene';
import styles from '../ask.module.css';

/** Every file's trip begins and ends inside the building. */
function play(root: HTMLElement): Draw {
  const trip = part<SVGPathElement>(root, 'trip');
  const sheets = parts(root, 'sheet');
  const abroad = part(root, 'abroad');
  const long = trip.getTotalLength();
  return (at) => {
    sheets.forEach((sheet, index) => {
      const lap = (at * 5 + index / 3) % 1;
      const spot = trip.getPointAtLength(long * (lap < 0.5 ? lap * 2 : 2 - lap * 2));
      put(sheet, spot.x, spot.y + 14, 'scale(.8)');
    });
    fade(abroad, span(at, 0.42, 0.6));
  };
}

export function BorderAsk(): ReactNode {
  return (
    <Ask
      ground={Ground.Green}
      law={<Translate id="losos.companies.ask.border.law">GDPR Art. 28, Chapter V</Translate>}
      play={play}
      title={
        <Translate id="losos.companies.ask.border.title">Who else processes it, and in which country?</Translate>
      }
      answer={
        <Translate id="losos.companies.ask.border.answer">
          Nobody else, and nowhere else. Data on the box has no cloud provider
          processing it and never leaves the EEA, so there is no processing
          agreement or transfer assessment to write for it.
        </Translate>
      }>
      <path
        fill="var(--land)"
        d="M40 420q-30-130 60-220T330 110t230 110 40 210-160 110-260-10T40 420z"
      />
      <path fill="var(--owned-wall)" d="M150 200h340v260H150z" />
      <path fill="var(--green)" d="M130 200l20-46h340l20 46z" />
      <path fill="var(--slab)" d="M150 460h340v10H150z" />
      <At x={236} y={420} scale={1.15}>
        <Person shirt="blue" look={3} />
      </At>
      <path fill="var(--wood)" d="M166 404h140v9H166z" />
      <path fill="var(--wood-side)" d="M176 413h8v47h-8zM288 413h8v47h-8zM330 420h140v8H330z" />
      <At x={400} y={420} scale={1.3}>
        <Box />
      </At>
      <path data-part="trip" className={clsx(styles.line, styles.dots)} d="M250 340q75-120 150 24" />
      {[0, 1, 2].map((index) => (
        <g key={index} data-part="sheet" transform={`translate(${290 + index * 36} 304) scale(.8)`}>
          <Sheet />
        </g>
      ))}
      <g data-part="abroad">
        <path className={styles.line} d="M600 70q-60 60-90 170" />
        <path className={styles.cross} d="M532 108l44 44M576 108l-44 44" />
      </g>
      <text x="96" y="500">
        <Translate id="losos.companies.ask.border.inside">The EEA</Translate>
      </text>
      <text x="634" y="50" textAnchor="end">
        <Translate id="losos.companies.ask.border.outside">Third countries</Translate>
      </text>
    </Ask>
  );
}
