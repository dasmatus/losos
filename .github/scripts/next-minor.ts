#!/usr/bin/env bun
// Writes the next minor version into the checkout, for lockfile-updates.yml.
//
//   bun .github/scripts/next-minor.ts
//
// The version goes in with the refresh, so the commit that gets the tag names
// its own release in every build of that source. A tree that is on
// the next minor already, from a refresh not released yet, stays on it.

import { MetainfoReleases } from "./metainfo-releases.ts";
import { ReleaseTree } from "./release-tree.ts";
import { ReleaseVersion } from "./release-version.ts";
import { newestTag } from "./sync-version.ts";

const newest = newestTag(await Bun.$`git ls-remote --tags --refs origin ${"v*"}`.text());
const version = ReleaseVersion.parse(newest)?.nextMinor();
if (!version) throw new Error(`no stable release tag on the remote (found "${newest}")`);
const files = await new ReleaseTree(process.cwd()).set(`v${version}`);
const metainfo = Bun.file(MetainfoReleases.path());
const today = new Date().toISOString().slice(0, 10);
await Bun.write(metainfo, new MetainfoReleases(await metainfo.text()).with(version, today));
console.log(`v${version}: ${[...files, MetainfoReleases.path()].join(", ")}`);
