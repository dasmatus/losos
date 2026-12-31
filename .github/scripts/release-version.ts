/** What a release tag's version decides: whether it is locked, and its kind. */
export class ReleaseVersion {
  private constructor(
    private readonly tagName: string,
    private readonly major: number,
    private readonly minor: number,
    private readonly suffix: string,
  ) {}

  /** The version a tag names, or nothing when the tag is not a release's. */
  static parse(tag: string): ReleaseVersion | undefined {
    const parts = /^v(\d+)\.(\d+)\.\d+(-[0-9A-Za-z]+(?:[.-][0-9A-Za-z]+)*)?$/.exec(tag);
    return parts ? new ReleaseVersion(tag, Number(parts[1]), Number(parts[2]), parts[3] ?? "") : undefined;
  }

  tag(): string {
    return this.tagName;
  }

  /** The version of the next minor release, without the leading v. */
  nextMinor(): string {
    return `${this.major}.${this.minor + 1}.0`;
  }

  /** From 1.0.0 on, release candidates included, a release and its tag never
   * change. Before that GitHub's setting alone decides. */
  mustBeImmutable(): boolean {
    return this.major >= 1;
  }

  isPrerelease(): boolean {
    return this.suffix !== "";
  }
}
