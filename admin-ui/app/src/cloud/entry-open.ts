import type { NavigateFunction } from "react-router-dom";
import { contentUrl, type Entry } from "./api";
import { openersFor } from "./openers";

/* Where a row of LosOS Cloud leads, and how it gets there. A folder or a
 * page of LosOS Cloud is a route in this document. Another page of the web
 * app (Diagrams at /diagrams/) is another document, so it takes this one's
 * place. A file nothing opens goes to a tab, as the browser shows it: in an
 * installed app a tab leaves the app's window, so only those take one. */

export type Way = "route" | "page" | "tab";

/** The address of a folder in the web app. */
export function folderHref(path: string): string {
  return path === "" ? "/files" : `/files/${path.split("/").map(encodeURIComponent).join("/")}`;
}

/** Where a row's name goes: a folder opens here, a file in its app or tab. */
export function entryHref(entry: Entry): string {
  if (entry.dir) return folderHref(entry.path);
  const opener = openersFor(entry)[0];
  return opener !== undefined ? opener.href(entry) : contentUrl(entry.path);
}

/** Path under the Cloud SPA (basename `/cloud`). Absolute `/cloud/…` hrefs
 *  become in-app routes so a click does not reload the document. */
export function cloudTo(href: string): string {
  return href.startsWith("/cloud/") ? href.slice("/cloud".length) || "/" : href;
}

/** How a row opens, by where its name goes. */
export function wayOf(entry: Entry): Way {
  if (entry.dir) return "route";
  const opener = openersFor(entry)[0];
  if (opener === undefined) return "tab";
  return opener.href(entry).startsWith("/cloud/") ? "route" : "page";
}

/** Follow an opener's address: a route here, or another page of the app. */
export function follow(href: string, navigate: NavigateFunction): void {
  if (href.startsWith("/cloud/")) navigate(cloudTo(href));
  else window.location.assign(href);
}

/** Open a row the way the link on its name does. */
export function openEntry(entry: Entry, navigate: NavigateFunction): void {
  const href = entryHref(entry);
  const way = wayOf(entry);
  if (way === "tab") window.open(href, "_blank", "noopener");
  else if (way === "route") navigate(cloudTo(href));
  else window.location.assign(href);
}
