import { expect, test } from 'bun:test';

import { newestFlatpak, publishedAndroid, type Asset, type Release } from './releases';

const asset = (name: string, size = 10): Asset => ({
  name,
  size,
  browser_download_url: `https://github.com/dasmatus/losos/releases/download/tag/${name}`,
});

const release = (
  tag: string,
  published: string | null,
  assets: Asset[],
  draft = false,
  prerelease = false,
): Release => ({
  tag_name: tag,
  draft,
  prerelease,
  published_at: published,
  body: null,
  assets,
});

const appImage = (tag: string): Asset[] => [
  asset(`losos-app-linux-x86_64-${tag}.AppImage`, 500),
  asset(`losos-app-linux-x86_64-${tag}.AppImage.sha256`, 70),
];

const apk = (tag: string): Asset[] => [
  asset(`losos-android-${tag}.apk`, 400),
  asset(`losos-android-${tag}.apk.sha256`, 70),
];

test('newestFlatpak takes the newest published release with its AppImage', () => {
  const found = newestFlatpak([
    release('v0.7.0', '2026-11-01T00:00:00Z', appImage('v0.7.0')),
    release('v0.8.0', '2026-12-01T00:00:00Z', appImage('v0.8.0'), false, true),
    release('v0.8.1', null, appImage('v0.8.1'), true),
  ]);
  expect(found?.tag).toBe('v0.8.0');
  expect(found?.image.name).toBe('losos-app-linux-x86_64-v0.8.0.AppImage');
  expect(found?.checksum?.name).toBe('losos-app-linux-x86_64-v0.8.0.AppImage.sha256');
});

test('newestFlatpak skips releases without the asset and ignores other tags', () => {
  const found = newestFlatpak([
    release('v0.7.0', '2026-11-01T00:00:00Z', appImage('v0.7.0')),
    release('v0.8.0', '2026-12-01T00:00:00Z', [asset('losos-app-linux-x86_64-other.AppImage')]),
    release('v0.9.0', '2026-12-10T00:00:00Z', []),
  ]);
  expect(found?.tag).toBe('v0.7.0');
  expect(newestFlatpak([release('v0.9.0', '2026-12-10T00:00:00Z', [])])).toBeNull();
});

test('publishedAndroid lists every published release with its APK, newest first', () => {
  const found = publishedAndroid([
    release('v0.7.0', '2026-11-01T00:00:00Z', apk('v0.7.0')),
    release('v0.9.0', '2026-12-10T00:00:00Z', []),
    release('v0.8.0', '2026-12-01T00:00:00Z', apk('v0.8.0'), false, true),
    release('v0.8.1', null, apk('v0.8.1'), true),
  ]);
  expect(found.map((choice) => choice.tag)).toEqual(['v0.8.0', 'v0.7.0']);
  expect(found[0].apk.name).toBe('losos-android-v0.8.0.apk');
  expect(found[0].checksum?.url).toEndWith('losos-android-v0.8.0.apk.sha256');
});
