/* Which pages of the box this document holds, and links that work from any
 * document.
 *
 * The shell at / holds the admin pages, LosOS Repos and LosOS Cloud. A page
 * load of an address under /cloud/ gets a document that holds LosOS Cloud
 * alone (src/cloud/main.tsx): it is reached through an edge's tunnel, where
 * the admin pages are not. Both have the same sidebar and command palette,
 * and both routers use the address as it is, so a page has one address
 * everywhere. What the shell draws names a page by that address, and these
 * turn it into a router link where this document holds the page and a plain
 * link (a page load) where another one does. */

import * as React from "react";
import { Link, useLocation, useNavigate } from "react-router-dom";

/** What this document holds: "" for the shell, "/cloud" for LosOS Cloud's
 *  own document, which holds nothing outside that path. */
const SiteBase = React.createContext("");

export const SiteBaseProvider = SiteBase.Provider;

/* What neither holds, since nginx or a service of its own answers it: the
 * wiki and knowledge bases, LosOS Forum and the blogs (modules/forum.nix),
 * LosOS Cloud's files and feeds, and the page an app opens to sign in,
 * which has no sidebar. LosOS Repos and the rest of LosOS Cloud are screens
 * of the shell. */
const ELSEWHERE = ["/cloud/api/", "/cloud/feed/", "/cloud/connect/", "/wiki/", "/kb/", "/manage/", "/forum/", "/blog/"];

/** Path, query and hash of an address on the box. Query strings must not
 *  ride inside `pathname`: React Router then never updates `useSearchParams`. */
export function hrefParts(href: string): { path: string; search: string; hash: string } {
  const hashAt = href.indexOf("#");
  const hash = hashAt >= 0 ? href.slice(hashAt) : "";
  const withoutHash = hashAt >= 0 ? href.slice(0, hashAt) : href;
  const q = withoutHash.indexOf("?");
  return {
    path: q >= 0 ? withoutHash.slice(0, q) : withoutHash,
    search: q >= 0 ? withoutHash.slice(q) : "",
    hash,
  };
}

/** The router path for `href` in the document that holds `base`, or null
 *  when another one serves it. The path only: query and hash stay on the
 *  caller (`useSiteLink` / `useSiteGo`). */
export function routeIn(base: string, href: string): string | null {
  const path = hrefParts(href).path;
  if (ELSEWHERE.some((prefix) => path === prefix.slice(0, -1) || path.startsWith(prefix))) return null;
  return path === base || path.startsWith(`${base}/`) ? path : null;
}

/** This page's address on the box. */
export function useSitePath(): string {
  return useLocation().pathname;
}

/** A link element for `render` props (Base UI) and React.cloneElement:
 *  a router link where this document holds `href`, else an <a>. */
export function useSiteLink(): (href: string, props?: Record<string, unknown>) => React.ReactElement {
  const base = React.useContext(SiteBase);
  return React.useCallback(
    (href: string, props: Record<string, unknown> = {}) => {
      const { path, search, hash } = hrefParts(href);
      const route = routeIn(base, path);
      return route === null ? (
        <a href={href} {...props} />
      ) : (
        <Link to={{ pathname: route, search, hash }} {...props} />
      );
    },
    [base],
  );
}

/** Go to `href` on the box: by the router when this document holds it,
 *  else by a page load. */
export function useSiteGo(): (href: string, state?: unknown) => void {
  const base = React.useContext(SiteBase);
  const navigate = useNavigate();
  return React.useCallback(
    (href: string, state?: unknown) => {
      const { path, search, hash } = hrefParts(href);
      const route = routeIn(base, path);
      if (route === null) window.location.assign(href);
      else navigate({ pathname: route, search, hash }, state === undefined ? undefined : { state });
    },
    [base, navigate],
  );
}

/** What this document holds, for `routeIn`. */
export function useSiteBase(): string {
  return React.useContext(SiteBase);
}
