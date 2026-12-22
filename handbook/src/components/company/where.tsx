import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import styles from './facts.module.css';

/** What, and where it is kept. */
const places: [ReactNode, ReactNode][] = [
  [
    <Translate id="losos.companies.where.files.what">Files, photos, calendars and contacts in LosOS Cloud</Translate>,
    <Translate id="losos.companies.where.files.where">On the box, on its encrypted disk</Translate>,
  ],
  [
    <Translate id="losos.companies.where.code.what">Code, issues and pull requests in LosOS Repos</Translate>,
    <Translate id="losos.companies.where.code.where">On the box</Translate>,
  ],
  [
    <Translate id="losos.companies.where.ai.what">What you type to Build with AI</Translate>,
    <Translate id="losos.companies.where.ai.where">On the box, where the model runs</Translate>,
  ],
  [
    <Translate id="losos.companies.where.admin.what">The admin pages</Translate>,
    <Translate id="losos.companies.where.admin.where">Your own network only</Translate>,
  ],
  [
    <Translate id="losos.companies.where.backup.what">Backups, if you set them up</Translate>,
    <Translate id="losos.companies.where.backup.where">
      A bucket you pick, encrypted on the box before they leave
    </Translate>,
  ],
  [
    <Translate id="losos.companies.where.remote.what">Remote access, if you set it up</Translate>,
    <Translate id="losos.companies.where.remote.where">Your own edge server</Translate>,
  ],
  [
    <Translate id="losos.companies.where.updates.what">Updates</Translate>,
    <Translate id="losos.companies.where.updates.where">
      Public source code comes in from GitHub. Your data does not go out.
    </Translate>,
  ],
];

export function Where(): ReactNode {
  return (
    <section className={styles.facts}>
      <h2 className={styles.title}>
        <Translate id="losos.companies.where.question">And where does the data live?</Translate>
      </h2>
      <dl className={styles.places}>
        {places.map(([what, where], index) => (
          <div key={index}>
            <dt>{what}</dt>
            <dd>{where}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
