#!/usr/bin/env bun
// The tag the Release workflow makes: the version in nix/version.nix.
//
//   bun .github/scripts/release-tag.ts COMMIT [VERSION]
//
// The file is read as COMMIT has it. With no VERSION the tag is that one. A VERSION may only name it again, or be a
// release candidate of it: a tag of another version would publish a system
// and apps whose source says something else.

import { ReleaseVersion } from "./release-version.ts";
import { run } from "./run-command.ts";
import { FILE, readVersion } from "./sync-version.ts";

export class ReleaseTag {
  /** `tree` is what nix/version.nix says. */
  constructor(private readonly tree: string) {}

  for(asked: string): string {
    const tag = asked === "" ? this.tree : `v${asked.replace(/^v/, "")}`;
    const version = ReleaseVersion.parse(tag);
    if (!version) throw new Error(`${tag} is not a version such as 1.0.0 or 1.0.0-rc.1`);
    if (tag === this.tree || (version.isPrerelease() && tag.startsWith(`${this.tree}-`))) return tag;
    throw new Error(`${FILE} says ${this.tree}, not ${tag}. Run bun .github/scripts/stamp-version.ts ${tag.replace(/-.*/, "")} and merge that first`);
  }
}

if (import.meta.main) {
  try {
    const [commit = "HEAD", asked = ""] = Bun.argv.slice(2);
    const text = run(["git", "show", `${commit}:${FILE}`]).stdout;
    console.log(new ReleaseTag(readVersion(text)).for(asked));
  } catch (error) {
    console.error(`::error::${error instanceof Error ? error.message : error}`);
    process.exitCode = 1;
  }
}
