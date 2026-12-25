#!/usr/bin/env bun
// Write a release tag over the version the checkout carries, and stage it.
//
//   bun .github/scripts/stamp-version.ts TAG
//
// A tag is usually made before version.yml's pull request moves the tree to
// it, so the jobs that build for a tag write it first
// (.github/actions/stamp-release). Staged, because Nix's git fetcher reads
// staged files. A name that is no release tag changes nothing.

import { ReleaseTree } from "./release-tree.ts";
import { run } from "./run-command.ts";
import { TAG_SHAPE } from "./sync-version.ts";

const tag = Bun.argv[2] ?? "";
if (TAG_SHAPE.test(tag)) {
  const top = run(["git", "rev-parse", "--show-toplevel"]).stdout.trim();
  const files = await new ReleaseTree(top).set(tag);
  if (files.length > 0) run(["git", "-C", top, "add", ...files]);
  console.log(files.length > 0 ? `wrote ${tag} to ${files.join(", ")}` : `the tree already says ${tag}`);
} else {
  console.log(`::notice::${tag || "this ref"} is not a release tag; the tree keeps its own version`);
}
