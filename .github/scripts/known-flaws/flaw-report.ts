// The issue about one package, as text.

import type { Finding } from "./flaw-match.ts";
import type { Flaw } from "./flaw.ts";
import type { NixpkgsPull } from "./github.ts";

enum Marker {
  Start = "<!-- known-flaws: ",
  End = " -->",
}

enum Limit {
  /** GitHub refuses an issue over 65,536 characters. */
  Rows = 100,
}

export class FlawReport {
  constructor(
    private readonly finding: Finding,
    private readonly pulls: readonly NixpkgsPull[],
  ) {}

  /** The package an issue of this check is about, or null for any other. */
  static package(body: string): string | null {
    return body.startsWith(Marker.Start) ? body.slice(Marker.Start.length, body.indexOf(Marker.End)) : null;
  }

  /** The flaws an earlier report names. */
  static flaws(body: string): string[] {
    return [...new Set(body.match(/CVE-\d{4}-\d{4,}/g) ?? [])];
  }

  title(): string {
    const { name, flaws } = this.finding;
    const count = flaws.length === 1 ? "1 serious flaw" : `${flaws.length} serious flaws`;
    return `known flaws: ${name} has ${count}${flaws.some((flaw) => flaw.exploited()) ? ", already used in attacks" : ""}`;
  }

  body(): string {
    const { name, systems, flaws } = this.finding;
    return [
      `${Marker.Start}${name}${Marker.End}`,
      `LosOS runs a version of \`${name}\` with known serious flaws. Only the version was compared, so LosOS may not use the part with the flaw.`,
      "",
      ...[...systems].map(([system, versions]) => `- ${system}: ${versions.join(", ")}`),
      "",
      "| Flaw | Score | Published | What it is |",
      "| --- | --- | --- | --- |",
      ...flaws.slice(0, Limit.Rows).map((flaw) => this.row(flaw)),
      ...(flaws.length > Limit.Rows ? ["", `And ${flaws.length - Limit.Rows} more with a lower score.`] : []),
      "",
      "### In nixpkgs",
      "",
      ...this.nixpkgs(),
      "",
      "### What to do",
      "",
      "Check whether LosOS uses the part with the flaw. If it does, take a newer nixpkgs, or carry the fix until nixpkgs has it. If it does not, or something else already stops it, add the flaw with its reason to `nix/accepted-flaws.json`. This issue is updated daily and closes once nothing is left.",
      "",
    ].join("\n");
  }

  private row(flaw: Flaw): string {
    const score = flaw.exploited() ? `${flaw.score()}, used in attacks` : String(flaw.score());
    return `| [${flaw.id()}](https://nvd.nist.gov/vuln/detail/${flaw.id()}) | ${score} | ${flaw.published()} | ${FlawReport.plain(flaw.summary())} |`;
  }

  /** What nixpkgs is doing about it, as lines. */
  nixpkgs(): string[] {
    if (this.pulls.length === 0) return ["No pull request found that names these flaws, or whose title starts with the package's name, since they were published. nixpkgs may have updated it under another name."];
    // GitHub would note a direct link on their pull request, every day.
    const list = this.pulls.map(({ number, title, state }) => `- [${number}](https://redirect.github.com/NixOS/nixpkgs/pull/${number}), ${state}: ${FlawReport.plain(title)}`);
    return [...list, "", "Not each of these is a fix. A merged one reaches LosOS with the next nixpkgs that has it."];
  }

  /** Strangers write these texts: no links, mentions or markup from them. */
  private static plain(text: string): string {
    return text.replace(/[<>|`@#[\]\\*]/g, " ").replace(/\s+/g, " ").trim();
  }
}
