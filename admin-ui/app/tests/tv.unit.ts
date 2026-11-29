/* The television's remote: which tile an arrow lands on, and when the
 * layout flag is on. No browser — the geometry is the whole question.
 *
 *   bun tests/tv.unit.ts
 */

import assert from './assert.ts';
import { nextFocus, type TvRect } from '../src/tv/nav.ts';
import {
  CATEGORY_ORDER,
  fileRows,
  issueCard,
  issueColumns,
  photoGroups,
  repoRows,
  settingRows,
  type TvIssueEntry,
  type TvIssueState,
  type TvSettings,
} from '../src/tv/apps-model.ts';
import { tvLayoutActive, userAgentLooksTv } from '../src/lib/tv.ts';

const tile = (id: string, x: number, y: number, width = 100, height = 80): TvRect => ({
  id,
  x,
  y,
  width,
  height,
});

/* Two rows, the way the home screen sits: glance, then the apps. */
const grid = [
  tile('health', 0, 0),
  tile('storage', 220, 0),
  tile('files', 0, 200),
  tile('photos', 220, 200),
  tile('code', 440, 200),
];

await (async () => {
  assert.equal(nextFocus(grid, 'health', 'right'), 'storage');
  assert.equal(nextFocus(grid, 'health', 'down'), 'files');
  assert.equal(nextFocus(grid, 'health', 'left'), null);
  assert.equal(nextFocus(grid, 'health', 'up'), null);
  assert.equal(nextFocus(grid, 'storage', 'down'), 'photos');
  assert.equal(nextFocus(grid, 'storage', 'left'), 'health');
  assert.equal(nextFocus(grid, 'photos', 'up'), 'storage');
  assert.equal(nextFocus(grid, 'photos', 'right'), 'code');
  assert.equal(nextFocus(grid, 'code', 'right'), null);
  assert.equal(nextFocus(grid, 'missing', 'right'), 'health');
  assert.equal(nextFocus([], 'health', 'down'), null);
  console.log('  ok   arrows stay in the row and the column');
})();

await (async () => {
  assert.equal(userAgentLooksTv('Mozilla/5.0 (SMART-TV; Linux; Tizen 6.5)'), true);
  assert.equal(userAgentLooksTv('Mozilla/5.0 (CrKey) Chrome'), true);
  assert.equal(userAgentLooksTv('AppleTV'), true);
  assert.equal(userAgentLooksTv('Mozilla/5.0 (X11; Linux x86_64) Chrome/120.0.0.0'), false);
  assert.equal(tvLayoutActive('off'), false);
  assert.equal(tvLayoutActive('on'), true);
  assert.equal(tvLayoutActive('auto'), false);
  (globalThis as { __LOSOS_FORCE_PLATFORM__?: string }).__LOSOS_FORCE_PLATFORM__ = 'tv';
  try {
    assert.equal(tvLayoutActive('off'), true, 'a forced set wins even Off');
    assert.equal(tvLayoutActive('auto'), true);
  } finally {
    delete (globalThis as { __LOSOS_FORCE_PLATFORM__?: string }).__LOSOS_FORCE_PLATFORM__;
  }
  console.log('  ok   the layout flag');
})();

const stateOf = (
  id: number,
  category: TvIssueState['category'],
  position: number,
  name: string,
): TvIssueState => ({ id, category, position, name });

const issueOf = (
  key: string,
  state: TvIssueState,
  sort: number,
  extra: Partial<TvIssueEntry> = {},
): TvIssueEntry => ({
  key,
  title: `Title ${key}`,
  state,
  priority: 3,
  assignee: null,
  labels: [],
  sort,
  ...extra,
});

await (async () => {
  const todo = stateOf(1, 'unstarted', 0, 'Todo');
  const doing = stateOf(2, 'started', 1, 'In Progress');
  const done = stateOf(3, 'done', 2, 'Done');
  const backlog = stateOf(9, 'backlog', -1, 'Backlog');
  const issues = [
    issueOf('LOS-3', doing, 1, { priority: 0 }),
    issueOf('LOS-2', todo, 2, { assignee: 'eva', labels: [{ name: 'bug' }] }),
    issueOf('LOS-1', todo, 1, { labels: [{ name: 'docs' }] }),
    issueOf('LOS-4', done, 4),
    issueOf('LOS-5', backlog, 5),
  ];
  const before = JSON.stringify({ states: [done, todo, doing], issues });
  const columns = issueColumns([done, todo, doing], issues, {
    people: [{ login: 'eva', fullName: 'Eva Nová' }],
  });
  assert.equal(JSON.stringify({ states: [done, todo, doing], issues }), before, 'the inputs are not mutated');
  assert.deepEqual(columns.map((c) => c.name), ['Todo', 'In Progress', 'Done']);
  assert.deepEqual(columns.map((c) => c.closed), [false, false, true]);
  assert.deepEqual(columns.map((c) => c.fallback), [false, false, false]);
  assert.deepEqual(columns[0].cards.map((c) => c.key), ['LOS-1', 'LOS-2']);
  assert.equal(columns[0].cards[1].assignee, 'Eva Nová', 'a login maps to the full name');
  assert.equal(columns[1].cards[0].priority, 0, 'priority 0 survives');
  assert.deepEqual(columns[0].cards[0].labels, ['docs']);
  assert.equal(issueCard(issueOf('LOS-9', todo, 9)).assignee, null, 'no assignee stays null');
  console.log('  ok   issue columns group, order and never mutate their input');
})();

await (async () => {
  const todo = stateOf(1, 'unstarted', 0, 'Todo');
  const backlog = stateOf(9, 'backlog', -1, 'Backlog');
  const done = stateOf(3, 'done', 2, 'Done');
  const issues = [
    issueOf('LOS-1', todo, 1),
    issueOf('LOS-2', todo, 2),
    issueOf('LOS-3', done, 3),
    issueOf('LOS-5', backlog, 5),
  ];
  const fallback = issueColumns([], issues);
  assert.deepEqual(
    fallback.map((c) => c.id),
    [...CATEGORY_ORDER],
  );
  assert.deepEqual(fallback.map((c) => c.closed), [false, false, false, true, true]);
  assert.deepEqual(fallback.map((c) => c.fallback), [true, true, true, true, true]);
  assert.deepEqual(fallback[0].cards.map((c) => c.key), ['LOS-5']);
  assert.equal(issueColumns([todo, { ...todo }], issues).length, 1, 'duplicate state ids collapse');

  const many = Array.from({ length: 6 }, (_, i) => issueOf(`M-${String(i)}`, todo, i));
  const capped = issueColumns([todo], many, { perColumn: 2 });
  assert.equal(capped[0].cards.length, 2, 'a column never exceeds its cap');
  assert.deepEqual(capped[0].cards.map((c) => c.key), ['M-0', 'M-1']);
  console.log('  ok   the category fallback, closed columns and caps');
})();

await (async () => {
  const files = [
    { id: 1, name: 'zeta.txt', path: 'zeta.txt', dir: false, size: 100, mtime: 1 },
    { id: 2, name: 'alpha', path: 'alpha', dir: true, size: 0, mtime: 2 },
    { id: 3, name: 'beta.txt', path: 'beta.txt', dir: false, size: 200, mtime: 3 },
  ];
  const before = JSON.stringify(files);
  assert.deepEqual(fileRows(files, 2).map((row) => row.name), ['alpha', 'beta.txt']);
  assert.equal(JSON.stringify(files), before);
  console.log('  ok   file rows put folders first and cap without mutating');
})();

await (async () => {
  const photos = Array.from({ length: 6 }, (_, i) => ({
    id: i + 1,
    name: `p${String(i)}.jpg`,
    taken: i < 3 ? `2026-01-0${String(i + 1)}` : `2025-12-0${String(i - 2)}`,
    mtime: 1_700_000_000 + i,
    etag: `e${String(i)}`,
  }));
  const before = JSON.stringify(photos);
  const groups = photoGroups(photos, 4, 2);
  assert.equal(groups.reduce((sum, group) => sum + group.photos.length, 0), 4);
  assert.deepEqual(groups.map((g) => g.id), ['2026-01', '2025-12']);
  assert.equal(JSON.stringify(photos), before);
  console.log('  ok   photo groups cap an unbounded index');
})();

await (async () => {
  const repo = (id: number, full_name: string, updated: string) => ({
    id,
    full_name,
    updated,
    description: '',
    private: false,
    default_branch: 'main',
  });
  const repos = [
    repo(1, 'a/old', '2026-01-01'),
    repo(2, 'a/new', '2026-11-01'),
    repo(3, 'b/same', '2026-11-01'),
    repo(4, 'c/mid', '2026-05-01'),
  ];
  const before = JSON.stringify(repos);
  assert.deepEqual(repoRows(repos, 2).map((row) => row.id), [2, 3]);
  assert.equal(JSON.stringify(repos), before);
  console.log('  ok   repositories keep a stable newest-first order');
})();

await (async () => {
  const settings: TvSettings = {
    hostName: 'mattbox',
    sharingMyStorage: false,
    sharingLocally: true,
    gpuEnable: false,
    proxyEnable: false,
    clusterEnable: true,
    shareCompute: false,
    computeWindowStart: '23:00',
    computeWindowEnd: '07:00',
    hardeningApparmor: false,
    hardeningMalloc: true,
    hardeningNosmt: false,
    hardeningUsbguard: false,
  };
  const rows = settingRows(settings);
  assert.deepEqual(
    rows.map((r) => r.id),
    ['host', 'sharing', 'local', 'proxy', 'cluster', 'compute', 'window', 'apparmor', 'malloc', 'nosmt', 'usbguard'],
  );
  assert.deepEqual(rows[0].value, { kind: 'text', text: 'mattbox' });
  assert.deepEqual(rows[1].value, { kind: 'message', key: 'tv.off' });
  assert.deepEqual(rows[2].value, { kind: 'message', key: 'tv.on' });
  assert.deepEqual(rows[6].value, { kind: 'text', text: '23:00–07:00' });
  assert.equal(JSON.stringify(settingRows(settings)), JSON.stringify(rows), 'the curated order is stable');
  console.log('  ok   settings are curated, ordered and read-only');
})();

await (async () => {
  /* Two cards in one column share an x-coordinate. Unique data-tv-item ids
   * are what make nextFocus able to tell them apart. */
  const cards = [tile('issue-LOS-1', 0, 0, 300, 120), tile('issue-LOS-2', 0, 140, 300, 120)];
  assert.equal(new Set(cards.map((c) => c.id)).size, 2);
  assert.equal(nextFocus(cards, 'issue-LOS-1', 'down'), 'issue-LOS-2');
  assert.equal(nextFocus(cards, 'issue-LOS-2', 'up'), 'issue-LOS-1');
  console.log('  ok   arrows move between cards stacked in one column');
})();

console.log('\nall television checks passed');
