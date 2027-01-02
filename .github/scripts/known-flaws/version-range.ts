// Whether a version lies in the range a flaw names.

export class Version {
  private readonly parts: readonly (number | string)[];

  /** nixpkgs' own suffix (`2.44-94`) counts patches, so it is left out. */
  constructor(text: string) {
    this.parts = text.replace(/^v(?=\d)/, "").split("-")[0].toLowerCase().match(/\d+|[a-z]+/g)?.map((part) => (/\d/.test(part) ? Number(part) : part)) ?? [];
  }

  compare(other: Version): number {
    const length = Math.max(this.parts.length, other.parts.length);
    for (let at = 0; at < length; at += 1) {
      const order = Version.order(this.parts[at] ?? 0) - Version.order(other.parts[at] ?? 0);
      if (order !== 0) return order;
      const [mine, theirs] = [String(this.parts[at] ?? 0), String(other.parts[at] ?? 0)];
      if (mine !== theirs) return mine < theirs ? -1 : 1;
    }
    return 0;
  }

  /** `10.6rc1` is before `10.6`; `10.6p2` is after it and before `10.6.1`. */
  private static order(part: number | string): number {
    if (typeof part === "number") return part;
    return /^(alpha|beta|pre|rc|dev)/.test(part) ? -1 : 0.5;
  }
}

export type Bounds = {
  readonly from?: string;
  readonly after?: string;
  readonly before?: string;
  readonly upTo?: string;
  readonly exactly?: string;
};

export interface Versions {
  holds(version: string): boolean;
}

export class VersionRange implements Versions {
  constructor(private readonly bounds: Bounds) {}

  /** A range with no upper end says nothing about where it was fixed. */
  holds(text: string): boolean {
    const version = new Version(text);
    const { from, after, before, upTo, exactly } = this.bounds;
    if (exactly !== undefined) return /^v?\d/.test(exactly) && version.compare(new Version(exactly)) === 0;
    if (before === undefined && upTo === undefined) return false;
    return (
      (!VersionRange.names(from) || version.compare(new Version(from)) >= 0) &&
      (!VersionRange.names(after) || version.compare(new Version(after)) > 0) &&
      (before === undefined || version.compare(new Version(before)) < 0) &&
      (upTo === undefined || VersionRange.endsIn(upTo, text))
    );
  }

  /** The kernel's lists end a series with `6.18.*`, all of 6.18. */
  private static endsIn(upTo: string, text: string): boolean {
    if (!upTo.endsWith("*")) return new Version(text).compare(new Version(upTo)) <= 0;
    const series = upTo.slice(0, -1).split(".").filter(Boolean);
    return new Version(text.split(".").slice(0, series.length).join(".")).compare(new Version(series.join("."))) <= 0;
  }

  private static names(bound: string | undefined): bound is string {
    return bound !== undefined && /\d/.test(bound);
  }
}

/** A reporter's list: what it calls unaffected wins over what it calls affected. */
export class ReportedVersions implements Versions {
  constructor(
    private readonly affected: readonly VersionRange[],
    private readonly unaffected: readonly VersionRange[],
    private readonly affectedOtherwise: boolean,
  ) {}

  /** "Affected unless listed" counts only where the list says what is safe. */
  holds(version: string): boolean {
    if (this.unaffected.some((range) => range.holds(version))) return false;
    return this.affected.some((range) => range.holds(version)) || (this.affectedOtherwise && this.unaffected.length > 0);
  }
}
