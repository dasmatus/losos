import React, {type ReactNode} from 'react';
import Link from '@docusaurus/Link';
import Translate from '@docusaurus/Translate';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {SOURCE, styles, type Action} from '@site/src/components/home';

/** The page of the newest release that has an installer ISO. The published
 * site is built knowing it, so the link needs no scripts; a build that was
 * not told lists every release instead. */
function useIsoPage(): string {
  const release = useDocusaurusContext().siteConfig.customFields?.isoRelease;
  return typeof release === 'string' && release ? release : `${SOURCE}/releases`;
}

/** The landing page's main button. */
export function useIsoDownload(): Action {
  return {href: useIsoPage(), label: <Translate id="losos.home.download">Download the latest ISO</Translate>};
}

/** Says before the app's stores that the app is no use without a box. */
export function AppNeedsBox(): ReactNode {
  const iso = (
    <Link href={useIsoPage()}>
      <Translate id="losos.home.app.iso">start with the latest ISO</Translate>
    </Link>
  );
  return (
    <p className={styles.prose}>
      <Translate id="losos.home.app.needsBox" values={{iso}}>
        {'The app opens a box you already have. If you have none yet, {iso}.'}
      </Translate>
    </p>
  );
}
