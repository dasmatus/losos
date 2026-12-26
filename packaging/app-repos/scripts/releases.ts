/* Picks the files of the LosOS app that published releases carry. Drafts are
 * ignored, prereleases count like any other, and the newest release with a
 * usable file wins, so a release that lacks one never hides an older one. */

export type Asset = {
  name: string;
  size: number;
  browser_download_url: string;
};

export type Release = {
  tag_name: string;
  draft: boolean;
  prerelease?: boolean;
  published_at: string | null;
  body: string | null;
  assets: Asset[];
};

export type AssetRef = { name: string; size: number; url: string };

export type FlatpakChoice = { tag: string; image: AssetRef; checksum: AssetRef | null };

export type AndroidChoice = { tag: string; apk: AssetRef; checksum: AssetRef | null };

function appImageName(tag: string): string {
  return `losos-app-linux-x86_64-${tag}.AppImage`;
}

function androidApkName(tag: string): string {
  return `losos-android-${tag}.apk`;
}

function assetRef(asset: Asset): AssetRef {
  return { name: asset.name, size: asset.size, url: asset.browser_download_url };
}

function checksumOf(release: Release, asset: Asset): AssetRef | null {
  const checksum = release.assets.find((candidate) => candidate.name === `${asset.name}.sha256`);
  return checksum === undefined ? null : assetRef(checksum);
}

export function publishedNewestFirst(releases: Release[]): Release[] {
  return releases
    .filter((release) => !release.draft && release.published_at !== null)
    .sort((a, b) => (b.published_at ?? '').localeCompare(a.published_at ?? ''));
}

export function newestFlatpak(releases: Release[]): FlatpakChoice | null {
  for (const release of publishedNewestFirst(releases)) {
    const image = release.assets.find((asset) => asset.name === appImageName(release.tag_name));
    if (image === undefined) continue;
    return { tag: release.tag_name, image: assetRef(image), checksum: checksumOf(release, image) };
  }
  return null;
}

export function publishedAndroid(releases: Release[]): AndroidChoice[] {
  const choices: AndroidChoice[] = [];
  for (const release of publishedNewestFirst(releases)) {
    const apk = release.assets.find((asset) => asset.name === androidApkName(release.tag_name));
    if (apk === undefined) continue;
    choices.push({ tag: release.tag_name, apk: assetRef(apk), checksum: checksumOf(release, apk) });
  }
  return choices;
}
