/* How a search the box answers becomes the palette's rows, and the one
 * line a group shows instead of rows while it looks or when it cannot. */

import type { MessageKey } from "@/lib/i18n";
import type { useT } from "@/lib/i18n-react";
import type { Item } from "./items";
import { rank } from "./match";
import type { Remote } from "./sources";

/** A line in place of, or under, the rows: still looking, or why not. */
export type Note = { text: string; busy: boolean } | null;

/* A remote group's rows. An answer to an earlier query stays on screen
 * while the next is on its way, narrowed to what is typed now, so the list
 * does not blink at every key and Enter never opens a row that no longer
 * matches. */
export function remoteItems<T>(
  remote: Remote<T>,
  query: string,
  toItem: (value: T) => Item,
  keep: (value: T) => boolean = () => true,
): Item[] {
  if (remote.kind !== "ready") return [];
  const items = remote.items.filter(keep).map(toItem);
  return remote.query === query.trim() ? items : rank(items, query);
}

interface NoteKeys {
  busy: MessageKey;
  signIn?: MessageKey;
  notUp?: MessageKey;
  failed: MessageKey;
}

/* What a remote group says instead of rows. Loading says so only while
 * there is nothing yet to show; an empty answer says nothing at all, since
 * "no files match" next to three pages that do would be noise. */
export function remoteNote<T>(remote: Remote<T>, keys: NoteKeys, t: ReturnType<typeof useT>): Note {
  switch (remote.kind) {
    case "loading":
      return { text: t(keys.busy), busy: true };
    case "blocked": {
      // A box without LosOS Repos simply has no repositories to list.
      if (remote.reason === "noGit") return null;
      const key = remote.reason === "signIn" ? keys.signIn : keys.notUp;
      return key === undefined ? null : { text: t(key), busy: false };
    }
    case "failed":
      return { text: t(keys.failed), busy: false };
    default:
      return null;
  }
}

/* The text group's one line for both searches: looking while neither has
 * anything to show yet, then that the cloud index is still being built, then
 * a failure. A search the box does not run (off, no LosOS Repos, not up yet)
 * says nothing; the other one still lists its hits. */
export function textNote<A, B>(cloud: Remote<A>, git: Remote<B>, t: ReturnType<typeof useT>): Note {
  const shown = (r: Remote<unknown>): boolean => r.kind === "ready" && r.items.length > 0;
  if ((cloud.kind === "loading" || git.kind === "loading") && !shown(cloud) && !shown(git)) {
    return { text: t("palette.text.looking"), busy: true };
  }
  if (cloud.kind === "ready" && cloud.partial) return { text: t("palette.text.partial"), busy: false };
  if (cloud.kind === "failed" || git.kind === "failed") return { text: t("palette.text.failed"), busy: false };
  return null;
}

