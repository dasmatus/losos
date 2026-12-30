import { expect, test } from 'bun:test';

import { AppDevice, StoreLink, thisDevice } from '../../admin-ui/app/src/lib/app-stores';

const phone = { maxTouchPoints: 5 };

test('the F-Droid button carries the fingerprint the handbook gives', async () => {
  const page = await Bun.file(`${import.meta.dir}/../docs/manual/offline-and-installing.md`).text();
  const repo = new URL(StoreLink.FDroid).hash.slice(1);
  expect(page).toContain(new URL(repo).searchParams.get('fingerprint')!);
  expect(page).toContain(repo.split('?')[0]!);
});

test('the AltStore buttons add the published source and pass AltStore PAL by', () => {
  for (const link of [StoreLink.AltStore, StoreLink.SideStore]) {
    expect(new URL(link).searchParams.get('url')).toBe('https://losos.dasmat.us/altstore.json');
  }
  expect(StoreLink.AltStore).toStartWith('altstore-classic://');
});

test('each device gets its own stores', () => {
  const device = (userAgent: string, platform = '', touch = { maxTouchPoints: 0 }) => thisDevice({ userAgent, platform, ...touch });
  expect(device('Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)', 'iPhone', phone)).toBe(AppDevice.Apple);
  expect(device('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', 'MacIntel', phone)).toBe(AppDevice.Apple);
  expect(device('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)', 'MacIntel')).toBe(AppDevice.Computer);
  expect(device('Mozilla/5.0 (Linux; Android 15; Pixel 9)', 'Linux armv8l', phone)).toBe(AppDevice.Android);
  expect(device('Mozilla/5.0 (X11; Linux x86_64)', 'Linux x86_64')).toBe(AppDevice.Linux);
  expect(device('Mozilla/5.0 (Windows NT 10.0; Win64; x64)', 'Win32')).toBe(AppDevice.Computer);
});
