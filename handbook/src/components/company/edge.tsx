import React, {type ReactNode} from 'react';
import Link from '@docusaurus/Link';
import Translate from '@docusaurus/Translate';
import styles from './facts.module.css';

/** From one box to several, behind an edge server of the company's own. */
export function OwnEdge(): ReactNode {
  return (
    <section className={styles.wash}>
      <div className={styles.facts}>
        <h2 className={styles.title}>
          <Translate id="losos.companies.edge.title">Your boxes, your edge, your domain</Translate>
        </h2>
        <p className={styles.words}>
          <Translate id="losos.companies.edge.body">
            Run an edge server of your own, in the office or on a server you rent
            from an EU host. Boxes on the same network find it by themselves
            within one 20-second scan.
          </Translate>
        </p>
        <ul className={styles.trio}>
          <li>
            <Translate id="losos.companies.edge.domain">
              Every box answers under your company's domain, with no port opened
              on any box. The boxes dial out, and nothing dials in.
            </Translate>
          </li>
          <li>
            <Translate id="losos.companies.edge.keys">
              The tunnel keys, the cluster token and the list of allowed boxes
              live on your edge. None of your traffic touches the LosOS project.
            </Translate>
          </li>
          <li>
            <Translate id="losos.companies.edge.optin">
              Boxes can lend each other spare disk and CPU through your edge. It is
              off by default, each box's owner switches it on, and it runs only in
              the hours they choose and only while the box is idle.
            </Translate>
          </li>
        </ul>
        <Link className={styles.link} to="/types/company-edge">
          <Translate id="losos.companies.edge.link">A company with its own edge</Translate>
        </Link>
      </div>
    </section>
  );
}
