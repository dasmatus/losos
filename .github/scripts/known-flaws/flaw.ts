// One record of the NVD, the US database of known flaws (CVE).

import { type Bounds, ReportedVersions, VersionRange, type Versions } from "./version-range.ts";

type CpeMatch = {
  readonly vulnerable: boolean;
  readonly criteria: string;
  readonly versionStartIncluding?: string;
  readonly versionStartExcluding?: string;
  readonly versionEndIncluding?: string;
  readonly versionEndExcluding?: string;
};
type ReportedVersion = {
  readonly version: string;
  readonly status: string;
  readonly versionType?: string;
  readonly lessThan?: string;
  readonly lessThanOrEqual?: string;
};
type Affected = {
  readonly product?: string;
  readonly collectionURL?: string;
  readonly defaultStatus?: string;
  readonly versions?: readonly ReportedVersion[];
};
export type FlawRecord = {
  readonly id: string;
  readonly published: string;
  readonly cisaExploitAdd?: string;
  readonly descriptions: readonly { readonly lang: string; readonly value: string }[];
  readonly metrics?: Readonly<Record<string, readonly { readonly cvssData: { readonly baseScore: number } }[]>>;
  readonly configurations?: readonly { readonly nodes: readonly { readonly cpeMatch: readonly CpeMatch[] }[] }[];
  readonly affected?: readonly { readonly affectedData: readonly Affected[] }[];
};

enum Serious {
  Score = 7,
}

/** Products of the same name that nixpkgs does not package under it. */
enum Elsewhere {
  Software = "^(node\\.js|go|rust|ruby|\\.net|macos|windows|android|iphone_os|wordpress|joomla.*)$",
  Collections = "wordpress\\.org|npmjs|crates\\.io|rubygems|nuget|pkg\\.go\\.dev",
}

type Claim = { readonly product: string; readonly range: Versions };

export class Flaw {
  constructor(private readonly record: FlawRecord) {}

  id(): string {
    return this.record.id;
  }

  /** The day it was published, as YYYY-MM-DD. */
  published(): string {
    return this.record.published.slice(0, 10);
  }

  /** Attacks with it have been seen, says the US agency CISA. */
  exploited(): boolean {
    return this.record.cisaExploitAdd !== undefined;
  }

  /** The highest CVSS 3 or 4 score anyone gave it, 0 when nobody did. */
  score(): number {
    const metrics = Object.entries(this.record.metrics ?? {}).filter(([name]) => !name.endsWith("V2"));
    return Math.max(0, ...metrics.flatMap(([, scores]) => scores.map(({ cvssData }) => cvssData?.baseScore ?? 0)));
  }

  serious(): boolean {
    return this.exploited() || this.score() >= Serious.Score;
  }

  /** The first sentence, short enough for a table. */
  summary(): string {
    const text = this.record.descriptions.find(({ lang }) => lang === "en")?.value ?? "";
    const line = text.replace(/\s+/g, " ").split(/(?<=[a-z)]\.) /)[0];
    return line.length > 240 ? `${line.slice(0, 237)}...` : line;
  }

  /** The NVD's own ranges where it has worked them out, else the reporter's. */
  claims(): Claim[] {
    const analysed = (this.record.configurations ?? []).flatMap(({ nodes }) => nodes.flatMap(({ cpeMatch }) => cpeMatch));
    return analysed.length > 0 ? analysed.filter(({ vulnerable, criteria }) => vulnerable && !Flaw.elsewhere(criteria)).map(Flaw.fromCpe) : this.reported();
  }

  private static elsewhere(criteria: string): boolean {
    return new RegExp(Elsewhere.Software).test(criteria.split(":")[10] ?? "");
  }

  private static fromCpe(match: CpeMatch): Claim {
    const [, , , , product, version] = match.criteria.split(":");
    const bounds: Bounds = /^[*-]$/.test(version)
      ? { from: match.versionStartIncluding, after: match.versionStartExcluding, before: match.versionEndExcluding, upTo: match.versionEndIncluding }
      : { exactly: version };
    return { product, range: new VersionRange(bounds) };
  }

  private reported(): Claim[] {
    const products = (this.record.affected ?? []).flatMap(({ affectedData }) => affectedData);
    const ours = products.filter(({ collectionURL }) => !new RegExp(Elsewhere.Collections).test(collectionURL ?? ""));
    return ours.map(({ product, defaultStatus, versions }) => {
      const named = (versions ?? []).filter(({ versionType }) => versionType !== "git");
      const ranges = (status: string) => named.filter((one) => one.status === status).map(Flaw.fromReport);
      const [affected, unaffected] = [ranges("affected"), ranges("unaffected")];
      return { product: product ?? "", range: new ReportedVersions(affected, unaffected, defaultStatus === "affected") };
    });
  }

  private static fromReport({ version, lessThan, lessThanOrEqual }: ReportedVersion): VersionRange {
    const single = lessThan === undefined && lessThanOrEqual === undefined;
    return new VersionRange(single ? { exactly: version } : { from: version, before: lessThan, upTo: lessThanOrEqual });
  }
}
