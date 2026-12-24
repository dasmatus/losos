import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import styles from './facts.module.css';

/** Why the order reached only one of the two offices. The laws are named:
 * the US CLOUD Act (2018), the Court of Justice's Schrems I (2015) and
 * Schrems II (2020), the EU-US Data Privacy Framework (2023). */
export function Law(): ReactNode {
  return (
    <section className={styles.deep} data-theme-dark="">
      <div className={styles.facts}>
        <h2 className={styles.title}>
          <Translate id="losos.companies.why.title">
            A server in Frankfurt does not make a US cloud European
          </Translate>
        </h2>
        <div className={styles.pair}>
          <p>
            <Translate id="losos.companies.why.cloudAct">
              The US CLOUD Act of 2018 lets American authorities require a US
              provider to hand over data in its possession, custody or control.
              Where the server stands does not matter. Who owns the provider does.
            </Translate>
          </p>
          <p>
            <Translate id="losos.companies.why.dpf">
              Personal data that goes to the US today rests on the EU-US Data
              Privacy Framework. The EU Court of Justice struck down both
              frameworks before it. A company whose files sit with a US provider
              is betting that the third one holds.
            </Translate>
          </p>
        </div>
      </div>
    </section>
  );
}

/** After the last question: what the page does not promise. */
export function Honest(): ReactNode {
  return (
    <section className={styles.accent}>
      <div className={styles.facts}>
        <h2 className={styles.title}>
          <Translate id="losos.companies.law.note.title">No software makes you compliant</Translate>
        </h2>
        <p className={styles.words}>
          <Translate id="losos.companies.law.note.body">
            LosOS does not claim to. It gives you measures that already work,
            so your records describe something real.
          </Translate>
        </p>
      </div>
    </section>
  );
}
