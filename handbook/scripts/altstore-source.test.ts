import { expect, test } from 'bun:test';

import { BUNDLE_ID, MIN_IOS, buildSource } from './altstore-source';
import type { Release } from './releases';

const ipa = (tag: string, size = 1000) => ({
  name: `losos-ios-${tag}.ipa`,
  size,
  browser_download_url: `https://github.com/dasmatus/losos/releases/download/${tag}/losos-ios-${tag}.ipa`,
});

const release = (tag: string, date: string | null, assets = [ipa(tag)], draft = false): Release => ({
  tag_name: tag,
  draft,
  published_at: date,
  body: null,
  assets,
});

test('lists published releases with an .ipa, newest first', () => {
  const source = buildSource(
    [
      release('v0.6.1', '2026-11-01T00:00:00Z'),
      release('v0.7.0', '2026-12-01T00:00:00Z'),
      release('v0.6.0', '2026-10-01T00:00:00Z', []),
      release('v0.8.0', null, [ipa('v0.8.0')], true),
    ],
    'dasmatus/losos',
  );
  const app = source.apps[0];
  expect(app.versions.map((v) => v.version)).toEqual(['0.7.0', '0.6.1']);
  expect(app.versions[0].downloadURL).toEndWith('/v0.7.0/losos-ios-v0.7.0.ipa');
  expect(app.versions[0].minOSVersion).toBe(MIN_IOS);
  expect(app.iconURL).toEndWith('/main/admin-ui/app/src-tauri/icons/ios/AppIcon-1024.png');
});

test('ignores an .ipa named for another tag', () => {
  const source = buildSource([release('v0.7.0', '2026-12-01T00:00:00Z', [ipa('v0.6.0')])], 'dasmatus/losos');
  expect(source.apps[0].versions).toEqual([]);
  expect(source.apps[0].iconURL).toContain('/main/');
});

test('matches the app the Tauri project builds', async () => {
  const conf = await Bun.file(`${import.meta.dir}/../../admin-ui/app/src-tauri/tauri.conf.json`).json();
  expect(conf.identifier).toBe(BUNDLE_ID);
  expect(conf.bundle.iOS.minimumSystemVersion).toBe(MIN_IOS);
});
