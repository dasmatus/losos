import {expect, test} from 'bun:test';

import {isoRelease} from './iso-release';
import type {Release} from './releases';

const release = (tag: string, date: string | null, files: string[], draft = false): Release => ({
  tag_name: tag,
  draft,
  published_at: date,
  body: null,
  assets: files.map((name) => ({name, size: 1, browser_download_url: ''})),
});

const ready = release('v0.9.0', '2026-12-25T00:00:00Z', ['losos-installer-v0.9.0.iso', 'losos-installer-v0.9.0.iso.sha256']);
const older = release('v0.8.0', '2026-12-16T00:00:00Z', ['losos-installer-v0.8.0.iso']);

test('the newest release with an ISO wins, whatever order they come in', () => {
  expect(isoRelease([older, ready], 'o/r')).toBe('https://github.com/o/r/releases/tag/v0.9.0');
});

test('a release still waiting for its ISO, or a draft, is passed over', () => {
  const waiting = release('v0.9.1', '2026-12-31T00:00:00Z', ['losos-installer-v0.9.1.iso.sha256']);
  const draft = release('v1.0.0', null, ['losos-installer-v1.0.0.iso'], true);
  expect(isoRelease([draft, waiting, ready, older], 'o/r')).toEndWith('/v0.9.0');
});

test('no ISO anywhere is an error, not a dead link', () => {
  expect(() => isoRelease([], 'o/r')).toThrow('no release');
});
