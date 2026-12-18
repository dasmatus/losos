/* The APIs a television's screens read, stubbed for tv.browser.ts. */

import type { Page, Route } from 'playwright';
import { shellRoutes, stash } from './harness.ts';

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/* App screens read the same APIs as the desk, so the fixtures below mirror
 * their real shapes (tests/tracker.browser.ts is the source of the tracker
 * ones). Registered after shellRoutes, so these explicit routes win. */
const NOW = '2026-11-29T08:00:00Z';
const FILE_ENTRIES = [
  { id: 1, path: 'Documents', name: 'Documents', dir: true, size: 0, mtime: 1_760_000_000, etag: 'd1', mime: '', favorite: false },
  { id: 2, path: 'notes.txt', name: 'notes.txt', dir: false, size: 1024, mtime: 1_760_000_100, etag: 'f1', mime: 'text/plain', favorite: false },
];
const PHOTOS = [
  { id: 11, path: 'p1.jpg', name: 'p1.jpg', mime: 'image/jpeg', mtime: 1_760_000_200, etag: 'p1', taken: '2026-01-01', people: [] },
  { id: 12, path: 'p2.jpg', name: 'p2.jpg', mime: 'image/jpeg', mtime: 1_760_000_300, etag: 'p2', taken: '2026-01-02', people: [] },
];
const REPOS = [
  { id: 1, owner: { login: 'matus' }, name: 'backup-tool', full_name: 'matus/backup-tool', description: 'Restore one folder at a time', private: false, visibility: 'public', default_branch: 'main', empty: false, fork: false, clone_url: '/repos/matus/backup-tool.git', created: NOW, updated: NOW, permissions: { admin: true, push: true, pull: true } },
  { id: 2, owner: { login: 'matus' }, name: 'notes', full_name: 'matus/notes', description: 'A public notebook', private: false, visibility: 'public', default_branch: 'main', empty: false, fork: false, clone_url: '/repos/matus/notes.git', created: NOW, updated: NOW, permissions: { admin: true, push: true, pull: true } },
];
const STATES = [
  { id: 1, projectId: 1, name: 'Todo', category: 'unstarted', color: '', position: 0 },
  { id: 2, projectId: 1, name: 'In Progress', category: 'started', color: '', position: 1 },
  { id: 3, projectId: 1, name: 'Done', category: 'done', color: '', position: 2 },
  { id: 4, projectId: 1, name: 'Canceled', category: 'canceled', color: '', position: 3 },
];
const LABELS = [
  { id: 1, name: 'bug', color: '#d1453b', description: '' },
  { id: 2, name: 'docs', color: '#2f7de1', description: '' },
];
const issue = (number: number, title: string, state: number, extra: Record<string, unknown> = {}) => ({
  id: number,
  projectId: 1,
  key: `LOS-${String(number)}`,
  number,
  title,
  body: '',
  state: STATES[state],
  priority: 0,
  estimate: null,
  assignee: 'matus',
  creator: 'matus',
  cycleId: null,
  parentId: null,
  parentKey: null,
  due: null,
  sort: number,
  repo: null,
  labels: [],
  comments: 0,
  children: 0,
  childrenClosed: 0,
  created: NOW,
  updated: NOW,
  startedAt: null,
  completedAt: null,
  canceledAt: null,
  url: `/repos/issues/LOS-${String(number)}`,
  ...extra,
});
const ISSUES = [
  issue(1, 'Restore one folder at a time', 2, { priority: 2, labels: [LABELS[0]] }),
  issue(2, 'Warn when the disk is nearly full', 1, { priority: 1, assignee: null, labels: [LABELS[1]] }),
  issue(3, 'Write the restore guide', 1, { priority: 0, assignee: 'eva' }),
  issue(4, 'Cancel the old plan', 3, { priority: 4 }),
];
const THUMB = await stash(
  'thumb.png',
  Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8AAAwAB/wFfV5kAAAAASUVORK5CYII='), (c) => c.charCodeAt(0)),
);

export async function stub(page: Page, signedIn = true) {
  await shellRoutes(page);
  await page.route('**/status.php', (route) => json(route, 200, { installed: true }));
  await page.route('**/api/health', (route) => json(route, 200, { ok: true }));
  await page.route('**/api/settings', (route) =>
    json(route, 200, {
      hostName: 'mattbox',
      sharingMyStorage: false,
      sharingLocally: false,
      gpuEnable: false,
      proxyEnable: false,
      clusterEnable: false,
      shareCompute: false,
      computeWindowStart: '23:00',
      computeWindowEnd: '07:00',
      hardeningApparmor: false,
      hardeningMalloc: false,
      hardeningNosmt: false,
      hardeningUsbguard: false,
    }),
  );
  await page.route('**/api/storage', (route) =>
    json(route, 200, { totalBytes: 480e9, usedBytes: 131e9, reserveBytes: 48e9 }),
  );
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));

  // Explicit app routes, after the shell's catch-all: the last route wins.
  await page.route('**/repos/api/v1/version', (route) => json(route, 200, { version: '1.0.0' }));
  await page.route('**/cloud/api/files?*', (route) =>
    json(route, 200, { folder: FILE_ENTRIES[0], entries: FILE_ENTRIES }),
  );
  await page.route('**/cloud/api/photos', (route) =>
    json(route, 200, { photos: PHOTOS, people: [], index: { total: 2, done: 2, faces: false, last: null } }),
  );
  await page.route(/\/cloud\/api\/preview\//, (route) =>
    route.fulfill({ status: 200, contentType: 'image/png', path: THUMB }),
  );
  await page.route('**/repos/api/v1/user/repos', (route) => json(route, 200, REPOS));
  await page.route('**/repos/api/v1/tracker', (route) =>
    json(route, 200, {
      me: 'matus',
      projects: [{ id: 1, key: 'LOS', name: 'LosOS', states: STATES, labels: LABELS, cycles: [] }],
      views: [],
      unread: 0,
      assigned: 2,
      people: [
        { login: 'matus', fullName: 'Matus Test' },
        { login: 'eva', fullName: '' },
      ],
      ai: false,
      today: '2026-11-29',
    }),
  );
  await page.route('**/repos/api/v1/tracker/issues*', (route) => json(route, 200, { issues: ISSUES }));

  if (!signedIn) await page.route('**/api/me', (route) => json(route, 401, { error: 'unauthorized' }));
}
