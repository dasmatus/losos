import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import {Actions} from '@site/src/components/home';
import {Building} from './building';
import {Caption} from './caption';
import {useScene} from './scene';
import {ride} from './tower-ride';
import {floors} from './tower-words';
import styles from './tower.module.css';

function Opening(): ReactNode {
  return (
    <>
      <h1 className={styles.title}>
        <Translate id="losos.companies.tower.title">Your company's cloud is downstairs</Translate>
      </h1>
      <p className={styles.words}>
        <Translate id="losos.companies.tower.body">
          LosOS turns an office mini-PC into a private cloud for your team's
          files, calendars, contacts and code. It runs in your own building,
          under EU law.
        </Translate>
      </p>
      <Actions
        primary={{
          to: '/types/company-edge',
          label: <Translate id="losos.companies.cta.plan">Plan a company setup</Translate>,
        }}
        secondary={{to: '/start/install', label: <Translate id="losos.home.cta.install">Install LosOS</Translate>}}
        hint={
          <Translate id="losos.home.fine">
            Free software under the AGPL. Runs on 64-bit Intel and AMD
            computers.
          </Translate>
        }
      />
    </>
  );
}

/** The page's opening: down through an office, floor by floor, to the box
 * in the cellar that keeps all of it. */
export function Tower(): ReactNode {
  const section = useScene(0, ride);
  return (
    <section ref={section} className={styles.tower} data-scene="tower">
      <div className={styles.pin}>
        <ol className={styles.captions}>
          <Caption className={styles.caption} from={-1} to={0.09} first>
            <Opening />
          </Caption>
          {floors.map((floor) => (
            <Caption key={floor.from} className={styles.caption} from={floor.from} to={floor.to}>
              <h2 className={styles.title}>{floor.title}</h2>
              <p className={styles.words}>{floor.body}</p>
            </Caption>
          ))}
        </ol>
        <Building />
      </div>
    </section>
  );
}
