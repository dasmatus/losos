/* The page of the newest published release that has its installer ISO. A new
 * release stands for hours before its ISO is built, and the front page keeps
 * pointing at the one before until then.
 *
 * Usage: bun scripts/iso-release.ts   prints LOSOS_ISO_RELEASE=<address>,
 *   which docusaurus.config.ts reads
 *   GITHUB_REPOSITORY  owner/name (default dasmatus/losos)
 *   GH_TOKEN           optional, raises the API's rate limit */

import {releases, type Release} from './releases';

export function isoRelease(all: Release[], repo: string): string {
  const [newest] = all
    .filter((one) => !one.draft && one.published_at !== null)
    .filter((one) => one.assets.some((asset) => asset.name === `losos-installer-${one.tag_name}.iso`))
    .sort((one, other) => other.published_at!.localeCompare(one.published_at!));
  if (newest === undefined) throw new Error('no release has an installer ISO');
  return `https://github.com/${repo}/releases/tag/${newest.tag_name}`;
}

if (import.meta.main) {
  const repo = Bun.env.GITHUB_REPOSITORY ?? 'dasmatus/losos';
  console.log(`LOSOS_ISO_RELEASE=${isoRelease(await releases(repo, Bun.env.GH_TOKEN), repo)}`);
}
