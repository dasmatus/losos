import { call, type Profile, type RequestOptions } from "@/lib/api";
import type { Repo } from "@/repos/api";

/* A person's own profile page (backend/documents-core/src/profiles/page.rs): what they are
 * proud of in their own words, a box for anything else, and which parts the
 * page shows in what order. */

export interface Accolade {
  /** One emoji, drawn as its medal. */
  emblem: string;
  title: string;
  note: string;
}

export interface OwnWords {
  title: string;
  body: string;
}

export type Showcase = "accolades" | "words" | "forum" | "repos";

export interface ProfilePage {
  accolades: Accolade[];
  words: OwnWords;
  /** The parts the page shows, top to bottom; one left out is hidden. */
  showcases: Showcase[];
}

/** A profile as an older box answers it has no `page`. */
export type PagedProfile = Profile & { page?: ProfilePage };

/** Every part a page can have, and the most of each (page.rs). */
export const allShowcases: readonly Showcase[] = ["accolades", "words", "forum", "repos"];
export const most = { accolades: 24, title: 60, note: 200, words: 2000 } as const;

export const emptyPage: ProfilePage = {
  accolades: [],
  words: { title: "", body: "" },
  showcases: [...allShowcases],
};

export function pagedProfile(name: string, options: RequestOptions = {}): Promise<PagedProfile> {
  return call<PagedProfile>(`/api/profiles/${encodeURIComponent(name)}`, options);
}

/** Change the reader's own page; what is left out stays as it is. */
export function savePage(change: Partial<ProfilePage>): Promise<PagedProfile> {
  return call<PagedProfile>("/api/account/page", {
    method: "POST",
    contentType: "application/json",
    body: JSON.stringify(change),
  });
}

/** The account a person's repositories are under: the box's owner has the
 *  one the box started with (modules/app-sign-in.nix). */
export function theirRepos(repos: readonly Repo[], person: Profile): Repo[] {
  const login = person.role === "owner" ? "notshared" : person.name;
  return repos
    .filter((repo) => repo.owner.login === login && !repo.empty)
    .sort((a, b) => b.updated.localeCompare(a.updated));
}

/** The same list with the entry at `from` moved by one step. */
export function moved<T>(all: readonly T[], from: number, by: 1 | -1): T[] {
  const next = [...all];
  const [one] = next.splice(from, 1);
  if (one !== undefined) next.splice(from + by, 0, one);
  return next;
}
