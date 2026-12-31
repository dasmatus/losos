import { pictureAddress } from "./diff/pictures";
import { gp } from "./paths";

/** The file a Markdown text is, so that what it names beside it is found. */
export interface Place {
  owner: string;
  repo: string;
  /** The commit it was read at, in full. */
  commit: string;
  /** The branch asked for; empty is the default one. */
  at: string;
  /** Its path in the repository. */
  path: string;
}

function decoded(part: string): string {
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
}

/** The path in the repository that `address` names from `place`, or null
 *  for one that leads out of it. A leading `/` is the repository's top. */
function pathOf(place: Place, address: string): string | null {
  const steps = address.startsWith("/") ? [] : place.path.split("/").slice(0, -1);
  for (const step of address.split("/").map(decoded)) {
    if (step === "" || step === ".") continue;
    if (step !== "..") steps.push(step);
    else if (steps.pop() === undefined) return null;
  }
  return steps.join("/");
}

/** Whether an address is about the repository: no site, no fragment. */
function within(address: string): boolean {
  return address !== "" && !/^(?:[a-z][a-z0-9+.-]*:|\/\/|[#?])/iu.test(address);
}

/** Where the box serves the picture `src` of the text at `place`. */
export function placedPicture(place: Place | null, src: string): string {
  if (place === null || !within(src) || src.startsWith("/repos/")) return src;
  const path = pathOf(place, src.replace(/[?#].*$/u, ""));
  return path === null || path === "" ? src : pictureAddress({ ...place, base: null, head: null }, place.commit, path);
}

/** The page of the file or folder `href` names from `place`. An address
 *  with a leading `/` stays one of the box. */
export function placedLink(place: Place | null, href: string): string {
  if (place === null || !within(href) || href.startsWith("/")) return href;
  const [, file = "", hash = ""] = /^([^?#]*)(?:\?[^#]*)?(#.*)?$/u.exec(href) ?? [];
  const path = pathOf(place, file);
  if (path === null) return href;
  const query = place.at === "" ? "" : `?ref=${encodeURIComponent(place.at)}`;
  const kind = path === "" || file.endsWith("/") ? "tree" : "blob";
  return gp(`/${[place.owner, place.repo, kind, ...path.split("/")].map(encodeURIComponent).join("/")}${query}${hash}`);
}
