#!/usr/bin/env bun
// The list of pull requests a release brings, for its notes.
//
//   GITHUB_REPOSITORY=... bun .github/scripts/release-notes.ts TAG COMMIT < RELEASES
//
// RELEASES is GitHub's list of releases, and the newest public, stable one
// from a v tag is where the list starts. GitHub's own generated notes come
// out empty here: history-scrub rewrites the merged commits, and GitHub ties
// no pull request to the rewritten ones. The subjects still name them.

import { run } from "./run-command.ts";

export type Listed = { tag_name: string; draft: boolean; prerelease: boolean };

export class ReleaseNotes {
  constructor(private readonly repository: string) {}

  /** The release before this one: GitHub lists the newest first. */
  static previous(releases: Listed[], tag: string): string | undefined {
    return releases.find((release) => !release.draft && !release.prerelease && /^v\d/.test(release.tag_name) && release.tag_name !== tag)?.tag_name;
  }

  /** One line for each pull request, newest first. A rewrite can leave a copy of a commit on both sides, so what `released` names is left out. */
  body(previous: string, tag: string, added: string[], released: string[]): string {
    const known = new Set(released.map((subject) => this.number(subject)));
    const lines = [...added].reverse().flatMap((subject) => {
      const number = this.number(subject);
      if (number === undefined || known.has(number)) return [];
      known.add(number);
      return [`* ${subject.replace(/ \(#\d+\)$/, "")} in https://github.com/${this.repository}/pull/${number}`];
    });
    const changelog = `**Full Changelog**: https://github.com/${this.repository}/compare/${previous}...${tag}`;
    return lines.length === 0 ? changelog : `## What's Changed\n${lines.join("\n")}\n\n${changelog}`;
  }

  /** The pull request a squash merge's subject ends with. */
  private number(subject: string): string | undefined {
    return / \(#(\d+)\)$/.exec(subject)?.[1];
  }
}

if (import.meta.main) {
  const [tag, commit] = Bun.argv.slice(2);
  const previous = ReleaseNotes.previous(await Bun.stdin.json(), tag);
  if (!previous) throw new Error("there is no earlier release to list the changes from");
  const subjects = (range: string) => run(["git", "log", "--reverse", "--format=%s", range]).stdout.split("\n").filter(Boolean);
  const notes = new ReleaseNotes(Bun.env.GITHUB_REPOSITORY ?? "");
  console.log(notes.body(previous, tag, subjects(`${previous}..${commit}`), subjects(`${commit}..${previous}`)));
}
