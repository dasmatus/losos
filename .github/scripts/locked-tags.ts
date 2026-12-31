import { ReleaseVersion } from "./release-version.ts";

/** Takes the tags that may not move out of the history scrub's list.
 *
 * Each line of the moved-refs file is `old new ref`. GitHub refuses to move
 * the tag of an immutable release, and a v1.0.0 or later tag never moves
 * at all, so such a tag keeps the commits it was made on. */
export class LockedTags {
  constructor(private readonly immutable: ReadonlySet<string>) {}

  movable(lines: string[]): string[] {
    return lines.filter((line) => !this.isLocked(line.trim().split(/\s+/)[2] ?? ""));
  }

  private isLocked(ref: string): boolean {
    if (!ref.startsWith("refs/tags/")) return false;
    const tag = ref.slice("refs/tags/".length);
    return this.immutable.has(tag) || (ReleaseVersion.parse(tag)?.mustBeImmutable() ?? false);
  }
}
