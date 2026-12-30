/* A box that answers the pages of the walk (no-waiting.browser.ts), each
 * answer late by the same time, as over a slow network. */
import type { Page, Route } from 'playwright';
import type { ShellMe } from './harness.ts';

export const walker: ShellMe = {
  name: 'matus',
  displayName: 'Matus',
  groups: ['losos-admins'],
  admin: true,
  spareKey: false,
  sections: ['storage', 'lab'],
  shared: ['mail', 'contacts', 'calendar', 'ci', 'cloud', 'git'],
};

const eva = { name: 'Eva', email: 'eva@mattbox.home.arpa' };
const letter = {
  id: 'm1', threadId: 't1', subject: 'Photos from the lake', from: [eva], to: [], receivedAt: '2026-10-20T17:04:00Z',
  preview: 'I put the photos in the shared folder.', seen: false, flagged: false, hasAttachment: false, pgp: null,
};
const file = {
  id: 7, path: 'Plans.md', name: 'Plans.md', dir: false, size: 10, mtime: 1_790_000_000, etag: 'a', mime: 'text/markdown', favorite: false,
};
const run = {
  id: 12, owner: 'juraj', repo: 'salmon', private: false, workflowFile: 'build.yml', workflowName: 'Build', number: 7, event: 'push',
  sha: '1234567890abcdef', gitRef: 'refs/heads/main', title: 'Boot faster', actor: 'juraj', state: 'success', message: '',
  created: 1_790_000_000, started: 1_790_000_005, finished: 1_790_000_065, jobs: [],
};

const settings = {
  sharingMyStorage: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false, clusterEnable: false, shareCompute: false,
  computeWindowStart: '23:00', computeWindowEnd: '07:00', hardeningMalloc: false, hardeningNosmt: false, hardeningUsbguard: false,
};

/* The later of two that match wins, as with page.route. */
const answers: [string, unknown][] = [
  ['**/api/**', {}],
  ['**/api/setup/claim', { claimed: true }],
  ['**/api/pins', { pins: [], limit: 24 }],
  ['**/api/me', walker],
  ['**/api/profiles', { people: [] }],
  ['**/api/state', { mode: 'mesh', sharing: true }],
  ['**/api/status', { state: 'idle', progress: 0, message: '' }],
  ['**/api/mail', {
    address: 'matus@mattbox.home.arpa', name: 'Matus', people: [],
    mailboxes: [{ id: 'a', name: 'Inbox', role: 'inbox', parentId: null, total: 1, unread: 1 }],
  }],
  ['**/api/mail/messages?**', { messages: [letter], total: 1 }],
  ['**/cloud/api/contacts', { contacts: [] }],
  ['**/api/contacts/suggest**', { suggestions: [] }],
  ['**/cloud/api/calendar/calendars', { calendars: [{ uri: 'personal', name: 'Personal', color: '#2563eb', count: 0, readOnly: false }] }],
  ['**/cloud/api/calendar/events?**', { events: [] }],
  ['**/cloud/api/files/recent', { entries: [file] }],
  ['**/cloud/api/files?**', { path: '', entries: [file] }],
  ['**/cloud/api/me', { user: 'matus', displayName: 'Matus', used: 10, quota: null }],
  ['**/office/api/files', { files: [] }],
  ['**/api/settings', settings],
  ['**/api/storage', { totalBytes: 64e9, usedBytes: 9e9, reserveBytes: 0, disks: [] }],
  ['**/api/options', { available: false, version: 0, options: [], stray: [], excluded: {} }],
  ['**/api/hive', { members: [], pending: [] }],
  ['**/api/apps', { apps: [] }],
  ['**/api/ci', { live: true, lend: 'idle', runners: [], repos: [], mesh: true, privateOnMesh: false, canChange: true }],
  ['**/api/ci/runs', { runs: [run] }],
  ['**/repos/api/v1/user', { id: 1, login: 'matus' }],
  ['**/repos/api/v1/user/repos', []],
  ['**/repos/api/v1/wikis**', []],
  ['**/kb/api/**', []],
];

export async function answerWalk(page: Page, late: number): Promise<void> {
  for (const [path, body] of answers) {
    await page.route(path, async (route: Route) => {
      await Bun.sleep(late);
      // A page left early drops its question.
      await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) }).catch(() => {});
    });
  }
}
