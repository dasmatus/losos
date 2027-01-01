import { contentUrl, type Entry } from "./api";
import { openersFor, type Opener } from "./openers";

/* Where a row of LosOS Cloud leads. A folder, a document and a diagram are
 * pages of the web app, which lib/site.tsx reaches. A file nothing opens
 * goes to a tab, as the browser shows it: in an installed app a tab leaves
 * the app's window, so only those take one. */

/** The address of a folder in the web app. */
export function folderHref(path: string): string {
  return path === "" ? "/cloud/files" : `/cloud/files/${path.split("/").map(encodeURIComponent).join("/")}`;
}

/** Where a row's name goes: a folder opens here, a file in its app or tab. */
export function entryHref(entry: Entry, among?: readonly Opener[]): string {
  if (entry.dir) return folderHref(entry.path);
  const opener = openersFor(entry, among)[0];
  return opener !== undefined ? opener.href(entry) : contentUrl(entry.path);
}

/** Whether a row opens in a tab: a file nothing of LosOS opens. */
export function inTab(entry: Entry, among?: readonly Opener[]): boolean {
  return !entry.dir && openersFor(entry, among).length === 0;
}

/** Open a row the way the link on its name does. */
export function openEntry(entry: Entry, go: (href: string) => void): void {
  if (inTab(entry)) window.open(entryHref(entry), "_blank", "noopener");
  else go(entryHref(entry));
}
