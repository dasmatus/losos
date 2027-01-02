/* A box that joined a local edge gateway, as its admin pages see it: the
 * routes lososd answers, stubbed (managed-box.browser.ts, managed-people.browser.ts). */

import type { Route } from 'playwright';
import { launch, serve } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();

export const url = 'http://192.168.1.2:8080';
const sections = ['storage', 'backup', 'apps', 'market', 'network', 'look', 'lab', 'access'];
const settings = {
  sharingMyStorage: false,
  hostName: 'office-box',
  gpuEnable: false,
  proxyEnable: true,
  clusterEnable: false,
  shareCompute: false,
  computeWindowStart: '23:00',
  computeWindowEnd: '07:00',
  hardeningMalloc: false,
  hardeningNosmt: false,
  hardeningUsbguard: false,
};
const document = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();
/* AI and repairs run here, so nothing but the gateway locks a switch. */
const running: Record<string, string> = { 'ai.disable': 'false', 'repair.enable': 'true' };
const listed = document.options.map((one: { name: string }) => ({ ...one, set: running[one.name] ?? null }));
const options = { ...document, available: true, stray: [], excluded: {}, options: listed };

/** The options the gateway sets; the others stay the box's own. */
export const managed = new Set(document.options.filter((one: { managed?: boolean }) => one.managed === true).map((one: { name: string }) => one.name));

/** What the gateway changed, as lososd wrote it down. */
const changes = [
  { at: 1_790_000_300, gateway: url, by: 'eva', kind: 'option', name: 'hardening.usbguard', value: 'true' },
  { at: 1_790_000_200, gateway: url, by: 'manage-key', kind: 'option', name: 'hostName', value: null },
  { at: 1_790_000_100, gateway: url, by: null, kind: 'call', route: 'POST /api/apps/compose', outcome: 'rejected' },
];

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Seen {
  joined?: boolean;
  admin?: boolean;
  /** What the box has set otherwise than above. */
  settings?: Partial<typeof settings>;
  width?: number;
}

export async function open(path: string, { joined = true, admin = true, settings: own = {}, width = 1280 }: Seen = {}) {
  const context = await browser.newContext({ viewport: { width, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  const posts: unknown[] = [];
  let member = joined;
  const edge = () => ({
    reachable: true,
    official: false,
    edges: [{ name: 'Office edge', url, source: 'lan', official: false, onNetwork: true }],
    lanSearched: true,
    configuredUrl: null,
    checkedAt: 1,
    path: { url, source: 'lan', name: 'Office edge' },
    manage: { candidate: { name: 'Office edge', url }, refused: null, managedBy: member ? url : null, active: member },
  });
  await page.route('**/api/**', (route) => json(route, 200, {}));
  for (const absent of ['domains', 'hidden']) await page.route(`**/api/${absent}`, (route) => json(route, 404, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, 200, {
      name: 'eva',
      displayName: 'Eva',
      groups: admin ? ['losos-admins'] : [],
      admin,
      spareKey: false,
      sections,
      standalone: true,
      managedBy: member ? { url, name: 'Office edge' } : null,
    }),
  );
  await page.route('**/api/people', (route) =>
    json(route, 200, {
      standalone: true,
      you: 'matus',
      sections,
      roles: [],
      rules: { twoFactor: true, passwordDays: 0 },
      people: [{ name: 'eva', displayName: 'Eva', email: '', groups: ['losos-apps'], disabled: false, twoFactor: true }],
    }),
  );
  await page.route('**/api/password-rules', (route) => json(route, 200, { script: '' }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, { ...settings, ...own }));
  await page.route('**/api/options', (route) => json(route, 200, options));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/edge', (route) => json(route, 200, edge()));
  await page.route('**/api/edge/changes', (route) => (admin ? json(route, 200, { changes }) : json(route, 403, {})));
  await page.route('**/api/edge/path', (route) => {
    const body = JSON.parse(route.request().postData() ?? '{}');
    posts.push(body);
    member = body.url != null;
    return json(route, 200, edge());
  });
  await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, context, errors, posts };
}

/** After the last check. */
export async function closeAll(): Promise<void> {
  await browser.close();
  await close();
}
