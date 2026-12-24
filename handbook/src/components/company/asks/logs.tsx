import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import {Ask, Ground} from '../ask';
import {place, play} from './plays/logs';
import styles from '../ask.module.css';

const days = Array.from({length: 42}, (_, index) => index);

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
