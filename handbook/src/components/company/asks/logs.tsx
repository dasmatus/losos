import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import {mix, smooth, span} from '../../lander/math';
import {Ask, Ground} from '../ask';
import {fade, parts, put, type Draw} from '../scene';
import styles from '../ask.module.css';

const days = Array.from({length: 42}, (_, index) => index);

/** Where the log of a day stands, newest first, winding down the wall. */
function place(age: number): [number, number] {
  const [row, column] = [Math.floor(age / 6), age % 6];
  return [64 + (row % 2 ? 5 - column : column) * 102, 52 + row * 82];
}

/** The days pass, and any older than a month drops off. */
function play(root: HTMLElement): Draw {
  const logs = parts(root, 'day');
  return (at) => {
    const today = mix(12, 42, smooth(span(at, 0.08, 0.85)));
    logs.forEach((log, index) => {
      const age = Math.max(0, today - index);
      const gone = span(age, 30, 34);
      const [x, y] = place(Math.floor(age));
      const [nextX, nextY] = place(Math.floor(age) + 1);
      const step = smooth(age % 1);
      put(
        log,
        mix(x, nextX, step),
        mix(y, nextY, step) + gone * 90,
        `rotate(${gone * 50}) scale(${1 - gone * 0.6})`,
      );
      fade(log, today > index ? (1 - gone) * mix(1, 0.35, span(age, 0, 30)) : 0);
    });
  };
}

export function LogsAsk(): ReactNode {
  return (
    <Ask
      ground={Ground.Plain}
      law={<Translate id="losos.companies.ask.logs.law">GDPR Art. 5(1)(e)</Translate>}
      play={play}
      title={<Translate id="losos.companies.ask.logs.title">How long do you keep logs?</Translate>}
      answer={
        <Translate id="losos.companies.ask.logs.answer">
          One month. The system log deletes itself after that, and build logs
          go after 30 days.
        </Translate>
      }>
      {days.map((day) => {
        const [x, y] = place(day);
        return (
          <g key={day} data-part="day" transform={`translate(${x} ${y})`} opacity={day < 30 ? 1 - day / 46 : 0}>
            <path fill="var(--accent)" d="M-34-34h68v68h-68z" />
          </g>
        );
      })}
      <path className={styles.line} d="M10 424H630" />
      <text x="14" y="458">
        <Translate id="losos.companies.ask.logs.limit">30 days</Translate>
      </text>
    </Ask>
  );
}
