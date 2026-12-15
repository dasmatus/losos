import React, {type ReactNode} from 'react';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useIsBrowser from '@docusaurus/useIsBrowser';
import {translate} from '@docusaurus/Translate';

/* The phone's menu for a reader without JavaScript, who gets neither the
 * bottom bar nor the sheet: a strip with the salmon and a Menu link to
 * #hb-nav, which the stylesheet turns into the sidebar as a sheet
 * (`:target`), and a backdrop link that closes it. Only in the server's
 * HTML, only on a phone (shell.css), and gone once React runs. */
export default function NoScriptBar(): ReactNode {
  const isBrowser = useIsBrowser();
  const salmon = useBaseUrl('/img/losos.png');
  const home = useBaseUrl('/');
  if (isBrowser) return null;
  const menu = translate({id: 'losos.tabs.menu', message: 'Menu', description: 'The no-script phone menu link'});
  const close = translate({
    id: 'theme.docs.sidebar.closeSidebarButtonAriaLabel',
    message: 'Close navigation bar',
    description: 'The ARIA label for close button of mobile sidebar',
  });
  return (
    <>
      <div className="hb-noscript-bar">
        <Link to={home}>
          <img src={salmon} alt="LosOS" width={32} height={32} />
        </Link>
        <a href="#hb-nav">{menu}</a>
      </div>
      <a href="#_" className="hb-noscript-backdrop" aria-label={close} tabIndex={-1} />
    </>
  );
}
