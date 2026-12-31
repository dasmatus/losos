#!/usr/bin/env bun
// Rewrites history-scrub's moved-refs file without the tags that may not move.
//
//   bun .github/scripts/keep-locked-tags.ts moved-refs

import { LockedTags } from "./locked-tags.ts";
import { GitHubReleases } from "./release-host.ts";

const path = Bun.argv[2] ?? "moved-refs";
const lines = (await Bun.file(path).text()).split("\n").filter(Boolean);
const releases = await GitHubReleases.fromEnvironment().releases();
const locked = new LockedTags(new Set(releases.filter((release) => release.immutable).map((release) => release.tag_name)));
const movable = locked.movable(lines);
console.log(`${lines.length - movable.length} locked tag(s) stay where they are`);
await Bun.write(path, movable.map((line) => `${line}\n`).join(""));
