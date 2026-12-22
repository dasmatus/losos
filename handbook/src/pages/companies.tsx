import React, {type ReactNode} from 'react';
import clsx from 'clsx';
import Layout from '@theme/Layout';
import Translate, {translate} from '@docusaurus/Translate';
import {BackupAsk} from '@site/src/components/company/asks/backup';
import {BorderAsk} from '@site/src/components/company/asks/border';
import {DiskAsk} from '@site/src/components/company/asks/disk';
import {GateAsk} from '@site/src/components/company/asks/gate';
import {LockAsk} from '@site/src/components/company/asks/lock';
import {LogsAsk} from '@site/src/components/company/asks/logs';
import {Auditors} from '@site/src/components/company/auditors';
import {OwnEdge} from '@site/src/components/company/edge';
import {Ending} from '@site/src/components/company/ending';
import {Honest, Law} from '@site/src/components/company/law';
import {Offices} from '@site/src/components/company/offices';
import company from '@site/src/components/company/palette.module.css';
import {Tower} from '@site/src/components/company/tower';
import {Where} from '@site/src/components/company/where';
import {Requirements, Soon, styles} from '@site/src/components/home';
import palette from '@site/src/components/lander/palette.module.css';

/** LosOS for companies in the EU and the EEA: down an office to the box in
 * its cellar, through a day beside an office that rents its cloud, and
 * past the auditors. Public build only. Every product claim is one the
 * handbook makes, and the page never says LosOS makes anyone compliant. */
export default function Companies(): ReactNode {
  return (
    <Layout
      title={translate({id: 'losos.companies.pageTitle', message: 'LosOS for companies'})}
      description={translate({
        id: 'losos.companies.description',
        message:
          "LosOS keeps a company's files, calendars and code on an encrypted box in its own office, under EU law, with no US cloud provider in between.",
      })}>
      <main className={clsx(palette.lander, company.company)}>
        <Tower />
        <Offices />
        <Law />
        <Auditors />
        <DiskAsk />
        <BorderAsk />
        <LogsAsk />
        <BackupAsk />
        <LockAsk />
        <GateAsk />
        <Honest />
        <Where />
        <OwnEdge />
        <div className={styles.page}>
          <Soon>
            <p className={styles.prose}>
              <Translate id="losos.companies.soon.intro">
                LosOS is pre-release software, with no support contract and no
                certification yet. These are the parts still being built.
              </Translate>
            </p>
          </Soon>
          <Requirements />
        </div>
        <Ending />
      </main>
    </Layout>
  );
}
