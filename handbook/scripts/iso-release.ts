/* The page of the newest published release that has its installer ISO. A new
 * release stands for hours before its ISO is built, and the front page keeps
 * pointing at the one before until then.
 *
 * Usage: bun scripts/iso-release.ts   prints LOSOS_ISO_RELEASE=<address>,
 *   which docusaurus.config.ts reads
 *   GITHUB_REPOSITORY  owner/name (default dasmatus/losos)
 *   GH_TOKEN           optional, raises the API's rate limit */

import {newestWith, releases, type Release} from './releases';

export function isoRelease(all: Release[], repo: string): string {
  const page = newestWith(all, repo, (tag) => `losos-installer-${tag}.iso`);
  if (page === undefined) throw new Error('no release has an installer ISO');
  return page;
}

if (import.meta.main) {
  const repo = Bun.env.GITHUB_REPOSITORY ?? 'dasmatus/losos';
  console.log(`LOSOS_ISO_RELEASE=${isoRelease(await releases(repo, Bun.env.GH_TOKEN), repo)}`);
}
