/* The AltStore source for the LosOS iOS app: a JSON document AltStore (and
 * SideStore) read to list an app, its versions and where each .ipa lives.
 * The .ipa is unsigned; AltStore signs it on the phone with the owner's own
 * Apple ID, so no Apple Developer account is needed on our side.
 *
 * Each published release whose assets carry a `losos-ios-<tag>.ipa` is one
 * version, newest first. The handbook workflow runs this after the site is
 * built and writes the result to build/altstore.json, so the source lives at
 * https://losos.dasmat.us/altstore.json.
 *
 * Usage: bun scripts/altstore-source.ts <out.json>
 *   GITHUB_REPOSITORY  owner/name (default dasmatus/losos)
 *   GH_TOKEN           optional, raises the API's rate limit */

export type Asset = { name: string; size: number; browser_download_url: string };
export type Release = {
  tag_name: string;
  draft: boolean;
  published_at: string | null;
  body: string | null;
  assets: Asset[];
};

export type Version = {
  version: string;
  date: string;
  localizedDescription: string;
  downloadURL: string;
  size: number;
  minOSVersion: string;
};

export type Source = {
  name: string;
  identifier: string;
  subtitle: string;
  website: string;
  apps: {
    name: string;
    bundleIdentifier: string;
    developerName: string;
    subtitle: string;
    localizedDescription: string;
    iconURL: string;
    category: string;
    versions: Version[];
  }[];
  news: never[];
};

/* Kept in step with admin-ui/app/src-tauri/tauri.conf.json by
 * altstore-source.test.ts. */
export const BUNDLE_ID = 'us.dasmat.losos.companion';
export const MIN_IOS = '15.0';

/** v0.7.0 -> 0.7.0; v0.7.0.1 -> 0.7.0.1. AltStore compares dotted numbers. */
export function versionOf(tag: string): string {
  return tag.replace(/^v/, '');
}

export function buildSource(releases: Release[], repo: string): Source {
  const versions: Version[] = [];
  for (const release of releases) {
    if (release.draft || release.published_at === null) continue;
    const ipa = release.assets.find((a) => a.name === `losos-ios-${release.tag_name}.ipa`);
    if (ipa === undefined) continue;
    versions.push({
      version: versionOf(release.tag_name),
      date: release.published_at,
      localizedDescription: `LosOS ${release.tag_name}. Release notes: https://github.com/${repo}/releases/tag/${release.tag_name}`,
      downloadURL: ipa.browser_download_url,
      size: ipa.size,
      minOSVersion: MIN_IOS,
    });
  }
  versions.sort((a, b) => b.date.localeCompare(a.date));
  const newest = versions[0]?.version;
  return {
    name: 'LosOS',
    identifier: 'us.dasmat.losos.source',
    subtitle: 'The LosOS app for iPhone and iPad',
    website: 'https://losos.dasmat.us/',
    apps: [
      {
        name: 'LosOS',
        bundleIdentifier: BUNDLE_ID,
        developerName: 'LosOS',
        subtitle: 'Your LosOS box from your phone',
        localizedDescription:
          'Connect to your LosOS box on the same network, check its fingerprint once, and use its pages: files, apps, settings and the rest of the admin pages.',
        iconURL: `https://raw.githubusercontent.com/${repo}/${newest === undefined ? 'main' : `v${newest}`}/admin-ui/app/src-tauri/icons/icon.png`,
        category: 'utilities',
        versions,
      },
    ],
    news: [],
  };
}

async function releases(repo: string, token: string | undefined): Promise<Release[]> {
  const all: Release[] = [];
  for (let page = 1; ; page++) {
    const response = await fetch(`https://api.github.com/repos/${repo}/releases?per_page=100&page=${page}`, {
      headers: {
        accept: 'application/vnd.github+json',
        'x-github-api-version': '2022-11-28',
        ...(token ? { authorization: `Bearer ${token}` } : {}),
      },
    });
    if (!response.ok) throw new Error(`GitHub answered ${response.status} for the release list`);
    const batch = (await response.json()) as Release[];
    all.push(...batch);
    if (batch.length < 100) return all;
  }
}

if (import.meta.main) {
  const out = Bun.argv[2];
  if (out === undefined) throw new Error('usage: bun scripts/altstore-source.ts <out.json>');
  const repo = Bun.env.GITHUB_REPOSITORY ?? 'dasmatus/losos';
  const source = buildSource(await releases(repo, Bun.env.GH_TOKEN), repo);
  await Bun.write(out, `${JSON.stringify(source, null, 2)}\n`);
  console.log(`${out}: ${source.apps[0].versions.length} iOS versions`);
}
