/* What the box of the walk (walk-box.ts) answers the pages of Settings and
 * the Store, each as late as the rest. */
import type { Page, Route } from 'playwright';
import { answerWalk, walker } from './walk-box.ts';

const sections = ['storage', 'mesh', 'network', 'backup', 'apps', 'account'];

const edge = {
  reachable: true, official: true, lanSearched: true, configuredUrl: null, checkedAt: 1_790_000_000,
  edges: [{ name: 'edge demo', url: 'http://edge.local:8443', source: 'lan', official: true }],
  discovery: { state: 'found', lastLookedAt: 1_790_000_000 },
};
const eva = { name: 'eva', displayName: 'Eva Mrkvova', email: 'eva@mattbox.home.arpa', groups: ['losos-storage'], disabled: false };
const target = {
  endpoint: 'https://s3.example.org', bucket: 'mattbox-backups', prefix: 'losos', region: 'eu', accessKeyId: 'AKIAEXAMPLE1234', hasSecret: true,
};

/* The later of two that match wins, as with page.route. */
const answers: [string, unknown][] = [
  ['**/api/me', { ...walker, standalone: true }],
  ['**/api/edge', edge],
  ['**/api/domains', { available: false, reason: 'noOfficialEdge' }],
  ['**/api/hidden', { available: false }],
  ['**/api/people', { standalone: true, you: 'matus', sections, rules: { twoFactor: false, passwordDays: 0 }, roles: [], people: [eva] }],
  ['**/api/backup', { target, last: null, job: null, erase: null, lastErase: null, graceSeconds: 900 }],
  ['**/api/user-apps', { apps: [], limits: { apps: 50, nameChars: 60, sourceBytes: 65536, dataBytes: 1048576 } }],
  ['**/api/store/**', { items: [], refreshing: false, unread: [] }],
];

export async function answerSettingsWalk(page: Page, late: number): Promise<void> {
  await answerWalk(page, late);
  for (const [path, body] of answers) {
    await page.route(path, async (route: Route) => {
      await Bun.sleep(late);
      // A page left early drops its question.
      await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) }).catch(() => {});
    });
  }
}
