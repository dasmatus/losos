#!/usr/bin/env bun
// Whether the history scrub has finished with the commit to release.
//
//   bun .github/scripts/release-scrubbed.ts COMMIT < HEADS
//
// HEADS are the commits the successful history-scrub runs on main were
// started for, one a line. Each of those runs read the whole history of its
// commit, so a run for COMMIT or for a later commit of main has read COMMIT.
// Main moving on meanwhile changes nothing about that. A run that rewrote main
// names a commit main no longer has, and does not count.

import { run } from "./run-command.ts";

export type Contains = (older: string, newer: string) => boolean;

export class Scrubbed {
  /** `contains` says whether `newer` has `older` in its history. */
  constructor(private readonly contains: Contains) {}

  /** The scrubbed commit of `main` that has `commit` in its history. */
  covering(commit: string, main: string, heads: string[]): string | undefined {
    return heads.find((head) => this.contains(head, main) && this.contains(commit, head));
  }
}

if (import.meta.main) {
  const [commit = "HEAD"] = Bun.argv.slice(2);
  const heads = (await Bun.stdin.text()).split("\n").filter(Boolean);
  // A replaced commit may be missing from the clone: git then fails, which is a no.
  const scrubbed = new Scrubbed((older, newer) => run(["git", "merge-base", "--is-ancestor", older, newer], { allowFail: true }).status === 0);
  const head = scrubbed.covering(commit, "HEAD", heads);
  if (head) {
    console.log(`history-scrub has finished with ${commit}: its run for ${head} passed.`);
  } else {
    console.error(`::error::history-scrub has not finished with ${commit} yet. Run this again once it has passed on main.`);
    process.exitCode = 1;
  }
}
