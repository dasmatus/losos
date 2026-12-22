import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import {Actions, SOURCE} from '@site/src/components/home';
import styles from './facts.module.css';

/** The page's last words and its two buttons. */
export function Ending(): ReactNode {
  return (
    <section className={styles.deep} data-theme-dark="">
      <div className={styles.facts}>
        <h2 className={styles.title}>
          <Translate id="losos.companies.closing.title">Set up LosOS for your company</Translate>
        </h2>
        <p className={styles.words}>
          <Translate id="losos.companies.closing.body">
            The company setup page shows boxes for each team, one edge for the
            office, and how the install goes. Try a single box first, in a
            virtual machine if you like.
          </Translate>
        </p>
        <div className={styles.buttons}>
          <Actions
            primary={{
              to: '/types/company-edge',
              label: <Translate id="losos.companies.cta.plan">Plan a company setup</Translate>,
            }}
            secondary={{
              href: SOURCE,
              label: <Translate id="losos.home.closing.source">Source on GitHub</Translate>,
            }}
          />
        </div>
      </div>
    </section>
  );
}
