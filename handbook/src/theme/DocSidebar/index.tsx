import React, {type ReactNode} from 'react';
import DocSidebar from '@theme-original/DocSidebar';
import type DocSidebarType from '@theme/DocSidebar';
import useIsBrowser from '@docusaurus/useIsBrowser';
import type {WrapperProps} from '@docusaurus/types';
import UnifiedSidebar from '@site/src/components/UnifiedSidebar';

type Props = WrapperProps<typeof DocSidebarType>;

/* Swap the docs sidebar for the admin UI's components once React is running.
 *
 * The server HTML and a reader without JavaScript get the original sidebar,
 * including the #hb-nav sheet, so nothing moves before hydration and the
 * page still works with scripts off. custom.css finds the new panel by its
 * provider's class (html:has(.hb-unified)) rather than a class on <html>:
 * Docusaurus rewrites the html element's class on every page. */
export default function DocSidebarWrapper(props: Props): ReactNode {
  const isBrowser = useIsBrowser();

  if (!isBrowser) return <DocSidebar {...props} />;
  return <UnifiedSidebar sidebar={props.sidebar} path={props.path} />;
}
