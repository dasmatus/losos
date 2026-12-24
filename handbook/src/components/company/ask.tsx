import React, {type ReactNode} from 'react';
import clsx from 'clsx';
import type {Draw} from './acting';
import {useScene} from './scene';
import styles from './ask.module.css';

/** The ground a question stands on. */
export enum Ground {
  Deep = 'deep',
  Green = 'green',
  Plain = 'plain',
  Violet = 'violet',
  Amber = 'amber',
  Night = 'night',
}

type Props = {
  ground: Ground;
  law: ReactNode;
  title: ReactNode;
  answer: ReactNode;
  still?: number;
  play: (root: HTMLElement) => Draw;
  children: ReactNode;
};

/** One question of the audit: the article it comes from, the answer, and a
 * picture that acts the answer out as the page scrolls. */
export function Ask({ground, law, title, answer, still = 1, play, children}: Props): ReactNode {
  const section = useScene(still, play);
  return (
    <section ref={section} className={clsx(styles.ask, styles[ground])} data-scene={ground}>
      <div className={styles.pin}>
        <div className={styles.sheet}>
          <div>
            <p className={styles.law}>{law}</p>
            <h3 className={styles.question}>{title}</h3>
            <p className={styles.answer}>{answer}</p>
          </div>
          <svg className={styles.show} viewBox="0 0 640 560" aria-hidden="true">
            {children}
          </svg>
        </div>
      </div>
    </section>
  );
}
