import {expect, test} from 'bun:test';

import {AppDevice, StoreLink} from '../../admin-ui/app/src/lib/app-stores';
import {appFile, appRelease, redirect} from './app-releases';
import type {Release} from './releases';

const release = (tag: string, date: string | null, files: string[], draft = false): Release => ({
  tag_name: tag,
  draft,
  published_at: date,
  body: null,
  assets: files.map((name) => ({name, size: 1, browser_download_url: ''})),
});

const whole = (tag: string, date: string | null, draft = false) =>
  release(tag, date, Object.values(AppDevice).map((device) => appFile(device, tag)), draft);

test('each badge leads to the newest release with that device\'s own file', () => {
  const older = whole('v0.8.0', '2026-12-16T00:00:00Z');
  const isoOnly = release('v0.9.0', '2026-12-25T00:00:00Z', ['losos-installer-v0.9.0.iso']);
  const halfway = release('v0.9.1', '2026-12-30T00:00:00Z', ['losos-android-v0.9.1.apk', 'losos-app-macos-v0.9.1.dmg.sha256']);
  const all = [whole('v1.0.0', null, true), older, halfway, isoOnly];
  expect(appRelease(all, 'o/r', AppDevice.Android)).toBe('https://github.com/o/r/releases/tag/v0.9.1');
  for (const device of [AppDevice.Apple, AppDevice.Linux, AppDevice.Windows, AppDevice.Mac]) {
    expect(appRelease(all, 'o/r', device)).toBe('https://github.com/o/r/releases/tag/v0.8.0');
  }
});

test('with no such file anywhere the badge lists every release', () => {
  expect(appRelease([], 'o/r', AppDevice.Mac)).toBe('https://github.com/o/r/releases');
});

test('every device has a badge that opens its page', () => {
  const links = new Set<string>(Object.values(StoreLink));
  for (const device of Object.values(AppDevice)) expect(links).toContain(`https://losos.dasmat.us/get/${device}/`);
});

test('the page moves on without a script', () => {
  const page = redirect('https://github.com/o/r/releases');
  expect(page).toContain('http-equiv="refresh" content="0; url=https://github.com/o/r/releases"');
  expect(page).not.toContain('<script');
});
