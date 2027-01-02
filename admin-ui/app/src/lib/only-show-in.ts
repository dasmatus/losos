/* "Only show in": a page, a sidebar entry or an action whose code is in the
 * tree before the release it is for. It names that release, and nobody sees
 * it until the page is built as that release or a later one. Settings
 * (`losos.*`) are listed in nix/only-show-in.nix instead. */

import { RELEASE } from "losos:build";
import { Release, type Tag } from "./release";

export type { Tag };

const running = Release.of(RELEASE);

/** Whether this build shows what is for `release`. Nothing named, always. */
export function onlyShowIn(release: Tag | undefined): boolean {
  return release === undefined || running.reaches(Release.of(release));
}
