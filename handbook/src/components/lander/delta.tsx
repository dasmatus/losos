import React, {type ReactNode} from 'react';
import Link from '@docusaurus/Link';
import Translate from '@docusaurus/Translate';
import styles from './delta.module.css';

/** From one box to a company, in the river's words. */
export function Delta(): ReactNode {
  return (
    <section className={styles.delta}>
      <h2 className={styles.title}>
        <Translate id="losos.home.setups.title">One stream or a whole delta</Translate>
      </h2>
      <p className={styles.words}>
        <Translate id="losos.home.setups.body">
          Every box starts on its own, on a home network. Later it can get
          a public address through an edge server, with no port opened at
          home. It can also lend its spare disk and CPU to other boxes,
          only in the hours you choose. A company can run several boxes
          behind its own edge. Each of these is a change of settings, not
          a reinstall.
        </Translate>
      </p>
      <p className={styles.links}>
        <Link to="/types">
          <Translate id="losos.home.setups.link">Types of setup</Translate>
        </Link>
        <Link to="/companies">
          <Translate id="losos.home.setups.companies">LosOS for companies</Translate>
        </Link>
      </p>
    </section>
  );
}
