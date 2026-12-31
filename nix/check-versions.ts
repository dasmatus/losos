#!/usr/bin/env bun
// check-versions: no LosOS package names a version of its own.
//
//   bun nix/check-versions.ts
//
// nix/version.nix is the release, and everything of ours follows it. A Nix
// package says `version = import ./release.nix;`. A package.json of the Bun
// workspace has no version: all of them are private, so nothing reads one.
// The crates, which must repeat it, are nix/check-crates.ts's.
import { HandVersions } from "./versions/scan.ts";

class VersionGate {
  private readonly root = `${import.meta.dir}/../`;

  private async nix(): Promise<string[]> {
    const listed = await Bun.$`git ls-files -z ${"*.nix"}`.cwd(this.root).quiet().text();
    const said: string[] = [];
    for (const path of listed.split("\0").filter(Boolean)) {
      const file = Bun.file(`${this.root}${path}`);
      if (!(await file.exists())) continue;
      said.push(...HandVersions.inNix(await file.text()).map((one) => `${path}: ${one}; use nix/release.nix`));
    }
    return said;
  }

  private async packages(): Promise<string[]> {
    const members = (await Bun.file(`${this.root}package.json`).json()).workspaces as string[];
    const manifests = ["package.json", ...members.map((member) => `${member}/package.json`)];
    const said = manifests.map(async (path) =>
      HandVersions.inPackage(await Bun.file(`${this.root}${path}`).json()).map((one) => `${path}: ${one}; leave the version out`),
    );
    return (await Promise.all(said)).flat();
  }

  async run(): Promise<void> {
    const said = [...(await this.nix()), ...(await this.packages())];
    if (said.length > 0) {
      console.error(said.join("\n"));
      throw new Error("check-versions: nix/version.nix is the one version of LosOS");
    }
    console.log("check-versions: every package follows nix/version.nix");
  }
}

await new VersionGate().run();
