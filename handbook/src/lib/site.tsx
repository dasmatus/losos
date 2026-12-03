import * as React from 'react';
import Link from '@docusaurus/Link';
import {useHistory, useLocation} from '@docusaurus/router';

/* The handbook's stand-in for admin-ui/app/src/lib/site.tsx.
 *
 * The admin UI's version routes through react-router, so a router <Link>
 * drawn in LosOS Cloud stays under /cloud. The handbook has no react-router
 * of its own and must not grow one: its links belong to Docusaurus, which
 * owns the history and the base URL of the published and the box build. The
 * names are the same, so the imported components need no change. */

type SiteLinkProps = React.ComponentProps<typeof Link> & {children?: React.ReactNode};

/** A Docusaurus link with the admin UI's call shape. */
export function useSiteLink(): (href: string, props?: Record<string, unknown>) => React.ReactElement {
  return React.useCallback(
    (href: string, props: Record<string, unknown> = {}) => (
      <Link to={href} {...(props as SiteLinkProps)} />
    ),
    [],
  );
}

/** The page's path, as Docusaurus knows it (base URL included). */
export function useSitePath(): string {
  return useLocation().pathname;
}

/** Go to an address through Docusaurus's history. */
export function useSiteGo(): (href: string, state?: unknown) => void {
  const history = useHistory();
  return React.useCallback((href: string) => history.push(href), [history]);
}

/* The admin UI narrows every link to the document under a router basename.
 * The handbook has one document and one router, so the provider is only
 * here to satisfy the same import; it deliberately changes nothing. */
const SiteBase = React.createContext('');

export const SiteBaseProvider = SiteBase.Provider;

export function useSiteBase(): string {
  return React.useContext(SiteBase);
}
