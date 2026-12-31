#!/usr/bin/env bun
// Publishes draft releases from publish-release.yml.
//
//   bun .github/scripts/publish-release.ts                  every draft that is ready
//   bun .github/scripts/publish-release.ts TAG [PART...]    one, without the parts named
//   bun .github/scripts/publish-release.ts --check TAG      say what is wrong, change nothing

import { ReleaseFiles } from "./release-files.ts";
import { GitHubReleases } from "./release-host.ts";
import { ReleasePublisher } from "./release-publisher.ts";

const words = Bun.argv.slice(2).filter(Boolean);
const check = words[0] === "--check";
const [tag, ...parts] = check ? words.slice(1) : words;
const host = GitHubReleases.fromEnvironment();
const publisher = new ReleasePublisher(host, ReleaseFiles.leaveOut(parts.join(" ")));

if (check) {
  const release = (await host.releases()).find((one) => one.tag_name === tag);
  if (!release) throw new Error(`${tag} has no release`);
  const problems = await publisher.problems(release);
  console.log(problems.length === 0 ? `${tag} has every file, and each matches its checksum` : problems.join("\n"));
  process.exitCode = problems.length === 0 ? 0 : 1;
} else if (tag) {
  await publisher.publishTag(tag);
} else {
  await publisher.publishReady();
}
