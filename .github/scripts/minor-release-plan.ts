/** Decides whether the merged lockfile refreshes become the next minor release. */

import { ReleaseVersion } from "./release-version.ts";
import type { ReleaseWeek } from "./release-week.ts";

export interface ReleaseFacts {
  /** The newest stable tag, such as v1.0.0. */
  newestTag: string;
  /** What keeps that tag's release from being complete; empty when it is. */
  unfinished: string[];
  /** The week's release: whether one has gone out since Monday. */
  week: ReleaseWeek;
  /** The newest finished CI run of a push to main; a cancelled one says nothing. */
  ci: { commit: string; conclusion: string } | undefined;
  /** The version that commit names in nix/version.nix, such as v1.1.0; "" when
   * the commit does not come after the tag. */
  treeVersion: string;
  /** Whether the history scrub is done with main's newest commit. */
  scrubbed: boolean;
  /** Whether the Release workflow is already running or waiting. */
  releasing: boolean;
}

export class MinorRelease {
  constructor(private readonly facts: ReleaseFacts) {}

  /** The next minor version, without the leading v. */
  version(): string {
    const version = ReleaseVersion.parse(this.facts.newestTag);
    if (!version || version.isPrerelease()) throw new Error(`${this.facts.newestTag} is no stable release tag`);
    return version.nextMinor();
  }

  /** The commit to tag: the one CI passed on, which main may have left behind since. */
  commit(): string {
    if (!this.facts.ci) throw new Error("no CI run to release from");
    return this.facts.ci.commit;
  }

  /** Every reason not to release now; none when it may go out. */
  waitsFor(): string[] {
    const { newestTag, unfinished, week, ci, treeVersion, scrubbed, releasing } = this.facts;
    const reasons: [boolean, string][] = [
      [!ci, "CI has not finished on main yet"],
      [ci !== undefined && ci.conclusion !== "success", `CI is red on main at ${ci?.commit}`],
      [treeVersion !== `v${this.version()}`, `no lockfile refresh has passed CI on main since ${newestTag}`],
      [unfinished.length > 0, `${newestTag} is not complete: ${unfinished.join(", ")}`],
      [!week.due(), `${newestTag} came out this week, and the next release is due on Monday`],
      [!scrubbed, "the history scrub is not done with main's newest commit"],
      [releasing, "a release is being started already"],
    ];
    return reasons.filter(([holds]) => holds).map(([, reason]) => reason);
  }
}
