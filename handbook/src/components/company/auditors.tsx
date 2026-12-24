import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import {At, Person, type Tone} from './art';
import styles from './ask.module.css';

const shirts: Tone[] = ['teal', 'rose', 'blue', 'amber', 'violet', 'green'];

/** The day's last visit: the auditors, a folder each. */
export function Auditors(): ReactNode {
  return (
    <section className={styles.arrival}>
      <div className={styles.lead}>
        <h2 className={styles.headline}>
          <span className={styles.clock}>16:40</span>{' '}
          <Translate id="losos.companies.audit.title">The auditors arrive with six questions</Translate>
        </h2>
        <p>
          <Translate id="losos.companies.audit.body">
            This is what the GDPR and NIS2 ask, and what the box in the cellar
            does about each.
          </Translate>
        </p>
      </div>
      <svg className={styles.queue} viewBox="0 0 1240 200" preserveAspectRatio="xMidYMin slice" aria-hidden="true">
        {shirts.map((shirt, index) => (
          <At key={shirt} x={130 + index * 196} y={214} scale={1.75}>
            <Person shirt={shirt} look={index} />
            <path fill="var(--metal-side)" d="M-6-31h43V6H-6z" />
            <path fill="var(--paper)" d="M2-23h27v4H2zM2-15h18v4H2z" />
          </At>
        ))}
      </svg>
    </section>
  );
}
