import React, {type ReactNode} from 'react';
import {translate} from '@docusaurus/Translate';
import Layout from '@theme/Layout';
import {GetApp} from '@/components/get-app';
import {useT} from '@/lib/i18n-react';
import {Requirements, Soon, styles} from '@site/src/components/home';
import {AppNeedsBox} from '@site/src/components/home/iso';
import {Closing} from '@site/src/components/lander/closing';
import {Delta} from '@site/src/components/lander/delta';
import palette from '@site/src/components/lander/palette.module.css';
import {River} from '@site/src/components/lander/river';
import {Screens} from '@site/src/components/lander/screens';

/** The public site's front page: a salmon swims home, and what LosOS is
 * passes on the way. Only the public build has it (docusaurus.config.ts
 * turns src/pages off for the box's own copy, whose root stays Welcome).
 * Every claim is one the handbook makes in more words. */
export default function Home(): ReactNode {
  const t = useT();
  return (
    <Layout
      title={translate({id: 'losos.home.pageTitle', message: 'A box for your files that looks after itself'})}
      description={translate({
        id: 'losos.home.description',
        message:
          'LosOS turns a small 64-bit PC into your own cloud for files, photos, calendar and code. It restarts every night and installs its own updates.',
      })}>
      <main className={palette.lander}>
        <River />
        <Screens />
        <Delta />
        <div className={styles.page}>
          <Soon />
          <Requirements />
          <section className={styles.section} id="app">
            <h2 className={styles.sectionTitle}>{t('getApp.title')}</h2>
            <AppNeedsBox />
            <GetApp />
          </section>
        </div>
        <Closing />
      </main>
    </Layout>
  );
}
