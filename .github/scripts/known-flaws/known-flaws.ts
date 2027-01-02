#!/usr/bin/env bun
// Opens an issue for each package of a box or an edge gateway that has a
// serious known flaw, and closes it once it is gone (known-flaws.yml).
//
//   bun .github/scripts/known-flaws/known-flaws.ts            print what it finds
//   bun .github/scripts/known-flaws/known-flaws.ts --issues   and bring the issues up to date
//
// Nothing is built: a few minutes, most of them waiting for the NVD.

import { type Finding, FlawMatch } from "./flaw-match.ts";
import { FlawFeed } from "./flaw-feed.ts";
import { FlawReport } from "./flaw-report.ts";
import { GitHub, type NixpkgsPull } from "./github.ts";
import { IssuePlan } from "./issue-plan.ts";
import { NixpkgsTitle } from "./nixpkgs-title.ts";
import { PublicCache } from "./public-cache.ts";
import { type Derivation, type Package, RunningPackages } from "./running-packages.ts";

enum System {
  Box = "install",
  Edge = "edge-gateway",
}

class KnownFlaws {
  private readonly cache = new PublicCache();
  private readonly feed = new FlawFeed();
  private readonly github = new GitHub(Bun.env.GITHUB_REPOSITORY ?? "dasmatus/losos", Bun.env.GH_TOKEN ?? "");

  async run(issues: boolean): Promise<void> {
    const running = [
      { system: "box", packages: await this.packages(System.Box) },
      { system: "edge gateway", packages: await this.packages(System.Edge) },
    ];
    const plan = new IssuePlan(issues ? await this.github.issues() : []);
    const recent = await this.feed.recent(new Date());
    const known = new Set(recent.map((flaw) => flaw.id()));
    const older = await this.feed.named(plan.flaws().filter((id) => !known.has(id)));
    const accepted = (await Bun.file("nix/accepted-flaws.json").json()) as Record<string, string>;
    const match = new FlawMatch(running, accepted, async (path) => ((await Bun.file(path).exists()) ? Bun.file(path).text() : ""));
    const findings = await match.findings([...recent, ...older]);
    console.log(`${recent.length} flaws read. ${running.map(({ system, packages }) => `${system}: ${packages.length} packages`).join(", ")}.\n`);
    const reports = new Map<string, FlawReport>();
    for (const finding of findings) {
      const report = new FlawReport(finding, Bun.env.GH_TOKEN ? await this.pulls(finding) : []);
      reports.set(finding.name, report);
      console.log(`- ${report.title()}: ${finding.flaws.map((flaw) => `${flaw.id()} (${flaw.score()})`).join(", ")}`);
      for (const line of report.nixpkgs()) console.log(`  ${line}`);
    }
    if (issues) await plan.apply(reports, this.github);
  }

  private async packages(system: System): Promise<Package[]> {
    const path = (await Bun.$`nix eval --raw ${`.#nixosConfigurations.${system}.config.system.build.toplevel.drvPath`}`.text()).trim();
    const shown = (await Bun.$`nix derivation show --recursive ${path}`.quiet().json()) as { derivations: Record<string, Derivation> };
    return new RunningPackages(shown.derivations, this.cache).of(path.replace("/nix/store/", ""));
  }

  /** By flaw first: a stopgap can sit in another package than the flaw. */
  private async pulls({ name, flaws }: Finding): Promise<NixpkgsPull[]> {
    const first = flaws.map((flaw) => flaw.published()).sort()[0];
    const found = new Map<number, NixpkgsPull>();
    for (const flaw of flaws.slice(0, 5)) {
      for (const pull of await this.github.nixpkgs(flaw.id())) found.set(pull.number, pull);
    }
    const title = new NixpkgsTitle(name);
    for (const words of title.words()) {
      for (const pull of await this.github.nixpkgs(`${words} created:>=${first}`)) {
        if (title.fits(pull.title)) found.set(pull.number, pull);
      }
    }
    return [...found.values()].sort((a, b) => b.number - a.number).slice(0, 10);
  }
}

await new KnownFlaws().run(Bun.argv.includes("--issues"));
