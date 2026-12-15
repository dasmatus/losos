import React, {type ReactElement} from 'react';
import Link from '@docusaurus/Link';

/* The handbook's answer to the SPA's lib/site.tsx, for the web UI's
 * components that link somewhere (the bottom bar's tabs). There the link is
 * a React Router link on the box; here it is Docusaurus's Link, which keeps
 * the page in the single-page app and prefetches the next one. The `href`
 * is already a full path under the handbook's base. */
export function useSiteLink(): (href: string, props?: Record<string, unknown>) => ReactElement {
  return (href, props = {}) => <Link to={href} {...props} />;
}
