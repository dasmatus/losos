import React, {type ReactNode} from 'react';
import clsx from 'clsx';
import Translate from '@docusaurus/Translate';
import {Caption} from './caption';
import {spendTheDay} from './office-day';
import {hours} from './office-hours';
import {Office} from './office';
import {Room} from './office-room';
import {useScene} from './scene';
import styles from './offices.module.css';

/** The office with the box and one that rents its cloud, side by side
 * through one working day. */
export function Offices(): ReactNode {
  const section = useScene(0.2, spendTheDay);
  return (
    <section ref={section} className={styles.offices} data-scene="offices">
      <div className={styles.pin}>
        <div className={styles.rooms} aria-hidden="true">
          <div className={clsx(styles.half, styles.rented)}>
            <Room office={Office.Rented} />
          </div>
          <div className={clsx(styles.half, styles.owned)}>
            <Room office={Office.Owned} />
          </div>
        </div>
        <ol className={styles.hours}>
          <Caption className={styles.wide} from={-1} to={0.1} first>
            <h2 className={styles.title}>
              <Translate id="losos.companies.day.title">Meanwhile, across the street</Translate>
            </h2>
            <p className={styles.words}>
              <Translate id="losos.companies.day.body">
                Another company does the same work, but rents its cloud from a
                US provider. Follow both offices through one Tuesday.
              </Translate>
            </p>
          </Caption>
          {hours.map((hour) => (
            <Caption key={hour.clock} className={styles.hour} from={hour.from} to={hour.to}>
              <h2 className={styles.title}>
                <span className={styles.clock}>{hour.clock}</span> {hour.title}
              </h2>
              <p className={styles.note}>
                <b>
                  <Translate id="losos.companies.day.rented">Rented cloud</Translate>
                </b>
                {hour.rented}
              </p>
              <p className={clsx(styles.note, styles.ours)}>
                <b>LosOS</b>
                {hour.owned}
              </p>
            </Caption>
          ))}
          <Caption className={styles.wide} from={0.87} to={2}>
            <h2 className={styles.title}>
              <Translate id="losos.companies.day.end.title">Which one is yours?</Translate>
            </h2>
            <p className={styles.words}>
              <Translate id="losos.companies.day.end.body">
                Same people, same work, same Tuesday. The difference is who
                keeps the files.
              </Translate>
            </p>
          </Caption>
        </ol>
      </div>
    </section>
  );
}
