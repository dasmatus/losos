/** Release tags by version, so v0.10.0 comes after v0.9.1. */
export class ReleaseOrder {
  static newestFirst(releases: string[]): string[] {
    return releases.toSorted((one, other) =>
      other.localeCompare(one, "en", { numeric: true }),
    );
  }

  /** The release before `release`, null for the oldest one. */
  static before(release: string, releases: string[]): string | null {
    const ordered = ReleaseOrder.newestFirst(releases);
    return ordered[ordered.indexOf(release) + 1] ?? null;
  }
}
