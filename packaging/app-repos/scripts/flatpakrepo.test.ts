import { expect, test } from 'bun:test';

import { flatpakRepoText } from './flatpakrepo';

test('points Flatpak at the repo and carries the public key when signed', () => {
  const text = flatpakRepoText({ origin: 'https://losos.dasmat.us/', gpgKey: 'mQINTestKey' });
  expect(text).toContain('[Flatpak Repo]\n');
  expect(text).toContain('Title=LosOS app\n');
  expect(text).toContain('Url=https://losos.dasmat.us/flatpak/repo\n');
  expect(text).toContain('Comment=The LosOS app for Linux\n');
  expect(text).toContain('GPGKey=mQINTestKey\n');
  expect(text).not.toContain('Tauri');
  expect(text).not.toContain('RuntimeRepo');
  expect(text.toLowerCase()).not.toContain('flathub');
});

test('leaves GPGKey out when unsigned', () => {
  const text = flatpakRepoText({ origin: 'https://losos.dasmat.us' });
  expect(text).toContain('Url=https://losos.dasmat.us/flatpak/repo\n');
  expect(text).not.toContain('GPGKey=');
});
