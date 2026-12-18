/* Tenor without its API. Google closed Tenor's search API, and tenor.com
 * refuses to be framed except for one page: the embed of a single GIF,
 * the one Tenor's own embed code uses. So a Tenor link sent in chat is
 * shown in that frame, and the picker's Tenor tab only opens Tenor's site
 * to copy a link from. */

/** Tenor's addresses. */
export enum TenorHost {
  Embed = "https://tenor.com/embed",
  Search = "https://tenor.com/search",
}

/** The post id of a link to one GIF on tenor.com, or null. */
export function tenorIdOf(text: string): string | null {
  const found = text.trim().match(/^https:\/\/(?:www\.)?tenor\.com\/(?:[a-z]{2}(?:-[A-Z]{2})?\/)?view\/[A-Za-z0-9%_-]*?-?(\d{4,24})(?:[?#]\S*)?$/);
  return found === null ? null : (found[1] ?? null);
}

/** The embed page of a post. */
export function tenorEmbed(id: string): string {
  return `${TenorHost.Embed}/${id}`;
}

/** Tenor's own search for some words, in a new tab. */
export function tenorSearch(words: string): string {
  const slug = words.trim().toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
  return slug === "" ? "https://tenor.com/" : `${TenorHost.Search}/${encodeURIComponent(slug)}-gifs`;
}

/** Whether this browser can frame Tenor here. LosOS Chat's page is
 *  cross-origin isolated (for the call models' threads), and Tenor's page
 *  does not opt in to that; only a credentialless frame may hold it, which
 *  Chromium-based browsers have. */
export function tenorFramable(): boolean {
  return typeof HTMLIFrameElement !== "undefined" && "credentialless" in HTMLIFrameElement.prototype;
}
